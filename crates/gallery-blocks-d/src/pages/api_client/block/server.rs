//! The Harbor API, simulated. `respond` runs on a worker thread inside `blocking`: it routes the
//! request, checks its credentials, builds the body, and works out how long each phase of the
//! exchange takes on the environment's network.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use super::answer::Answer;
use super::endpoints::{answer, guard};
use super::outgoing::{Outgoing, Target, base64};
use super::response::{Response, Timing};

/// What the server remembers between requests: whether the fare engine has failed yet, which
/// environments already have a connection open, and a seed for the jitter.
#[derive(Default)]
pub struct ServerState {
    pub reprice_failed: AtomicBool,
    warm: [AtomicBool; 3],
    seed: AtomicU64,
    serial: AtomicU64,
}

pub type Server = Arc<ServerState>;

/// The hosts of the three environments: name, remote address, round trip in ms.
const HOSTS: [(&str, &str, f32); 3] = [
    ("localhost:8080", "127.0.0.1:8080", 0.4),
    ("api.staging.harbor.dev", "18.194.32.71:443", 31.0),
    ("api.harbor.dev", "52.29.118.204:443", 22.0),
];

/// What the request needs to show before it is answered.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Guard {
    Open,
    Bearer,
    AdminKey,
    Basic,
}

impl ServerState {
    /// A number in `0.0..1.0`, different every call.
    fn jitter(&self) -> f32 {
        let mut x = self
            .seed
            .fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed)
            ^ 0x2545_F491;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % 10_000) as f32 / 10_000.0
    }

    /// Closes every kept-alive connection, as an idle minute does.
    pub fn forget_connections(&self) {
        for warm in &self.warm {
            warm.store(false, Ordering::Relaxed);
        }
    }

    fn request_id(&self) -> String {
        let n = self.serial.fetch_add(1, Ordering::Relaxed);
        format!("req_{:012x}", 0x5f3a_91c2_0000 + n * 0x1d3b)
    }
}

/// Answers `out`, or says why it could not be sent at all.
pub fn respond(server: &ServerState, out: &Outgoing) -> Result<Response, String> {
    let target = out
        .target()
        .ok_or_else(|| format!("Not a URL: {}", out.url))?;
    let Some(env) = HOSTS.iter().position(|(host, ..)| *host == target.host) else {
        return Err(format!("Could not resolve host {}", target.host));
    };
    let path = target
        .path
        .strip_prefix("/v2")
        .unwrap_or(&target.path)
        .to_owned();
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let found =
        refused(guard(&segments), out).unwrap_or_else(|| answer(server, out, &target, &segments));
    Ok(finish(server, out, &target, env, found))
}

/// The 401 a request gets when its credentials are missing or wrong.
fn refused(guard: Guard, out: &Outgoing) -> Option<Answer> {
    let unauthorized = |title: &str, detail: &str| {
        Some(Answer::problem(
            401,
            "unauthorized",
            title,
            detail,
            vec![("WWW-Authenticate".into(), "Bearer realm=\"harbor\"".into())],
        ))
    };
    match guard {
        Guard::Open => None,
        Guard::Bearer => {
            let given = out.header("Authorization").unwrap_or_default();
            let token = given.strip_prefix("Bearer ").unwrap_or_default().trim();
            if token.is_empty() {
                unauthorized(
                    "Missing bearer token",
                    "This endpoint needs a token. Send `Authorization: Bearer <token>`.",
                )
            } else if token != out.token {
                unauthorized(
                    "Invalid token",
                    "The token is malformed, expired or was issued for another environment.",
                )
            } else {
                None
            }
        }
        Guard::AdminKey => {
            let key = out.header("X-Harbor-Key").unwrap_or_default();
            (key.is_empty() || key != out.admin_key).then(|| {
                Answer::problem(
                    401,
                    "unauthorized",
                    "Missing staff key",
                    "Admin endpoints need a valid `X-Harbor-Key` header.",
                    Vec::new(),
                )
            })
        }
        Guard::Basic => {
            let expected = format!(
                "Basic {}",
                base64(&format!("ops@harbor.dev:{}", out.admin_key))
            );
            let given = out.header("Authorization").unwrap_or_default();
            (out.admin_key.is_empty() || given != expected).then(|| {
                Answer::problem(
                    401,
                    "unauthorized",
                    "Bad credentials",
                    "The username or password is wrong.",
                    vec![(
                        "WWW-Authenticate".into(),
                        "Basic realm=\"harbor-ops\"".into(),
                    )],
                )
            })
        }
    }
}

/// Adds the headers every answer carries and the timing of the exchange.
fn finish(
    server: &ServerState,
    out: &Outgoing,
    target: &Target,
    env: usize,
    found: Answer,
) -> Response {
    let body = found.body.as_ref().map(|b| b.compact()).unwrap_or_default();
    let (_, remote, rtt) = HOSTS[env];
    let reused = server.warm[env].swap(true, Ordering::Relaxed);
    let j = |spread: f32| 1.0 + (server.jitter() - 0.5) * spread;
    let cold = !reused;
    let timing = Timing {
        dns: if cold && env > 0 { 14.0 * j(0.8) } else { 0.0 },
        connect: if cold { rtt * j(0.3) } else { 0.0 },
        tls: if cold && target.secure {
            2.0 * rtt * j(0.3)
        } else {
            0.0
        },
        send: 0.3 + out.body.len() as f32 / 4000.0,
        wait: rtt * j(0.2) + found.work_ms * j(0.3),
        download: 0.4 + body.len() as f32 / if env == 0 { 40_000.0 } else { 2_600.0 },
    };

    let mut headers = vec![
        ("Date".to_owned(), http_date(out.now)),
        ("Content-Type".to_owned(), found.content_type().to_owned()),
        ("Content-Length".to_owned(), body.len().to_string()),
        ("Server".to_owned(), "harbor-gateway/2.14.3".to_owned()),
        ("X-Request-Id".to_owned(), server.request_id()),
        ("X-RateLimit-Limit".to_owned(), "600".to_owned()),
        (
            "X-RateLimit-Remaining".to_owned(),
            (571 - server.serial.load(Ordering::Relaxed) % 500).to_string(),
        ),
    ];
    if body.is_empty() {
        headers.retain(|(n, _)| n != "Content-Type");
    }
    if target.secure {
        headers.push((
            "Strict-Transport-Security".to_owned(),
            "max-age=63072000; includeSubDomains".to_owned(),
        ));
    }
    headers.push(("Vary".to_owned(), "Accept, Accept-Encoding".to_owned()));
    headers.extend(found.headers);
    Response {
        status: found.status,
        reason: reason(found.status),
        headers,
        cookies: found.cookies,
        body,
        timing,
        remote: remote.to_owned(),
        protocol: if target.secure { "HTTP/2" } else { "HTTP/1.1" },
        tls: target.secure.then_some("TLS 1.3 · TLS_AES_128_GCM_SHA256"),
        reused,
    }
}

pub fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        422 => "Unprocessable Content",
        500 => "Internal Server Error",
        _ => "",
    }
}

/// `Sat, 17 Oct 2026 14:05:12 GMT`. The session is one day long, so only the time moves.
fn http_date(now: i64) -> String {
    let rest = now.rem_euclid(86_400);
    format!(
        "Sat, 17 Oct 2026 {:02}:{:02}:{:02} GMT",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}
