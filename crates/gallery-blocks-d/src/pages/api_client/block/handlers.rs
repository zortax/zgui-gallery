//! The endpoints that do more than return their fixture.

use std::sync::atomic::Ordering;

use super::answer::{Answer, query};
use super::fixtures::{ROUTES, sailings};
use super::json::{Json, parse, quoted};
use super::outgoing::{Outgoing, Target};
use super::response::Cookie;
use super::server::ServerState;

pub fn not_found(detail: &str) -> Answer {
    Answer::problem(404, "not-found", "Not found", detail, Vec::new())
}

pub fn list(rows: Vec<String>, work_ms: f32) -> Answer {
    let total = rows.len();
    Answer::ok(
        200,
        work_ms + total as f32 * 3.0,
        &format!(
            r#"{{"data": [{}], "meta": {{"count": {total}, "next_cursor": null}}}}"#,
            rows.join(",")
        ),
    )
}

pub fn session_cookie(value: &str, expires: &str) -> Cookie {
    Cookie {
        name: "harbor_session".into(),
        value: value.into(),
        domain: ".harbor.dev".into(),
        path: "/".into(),
        expires: expires.into(),
        http_only: true,
        secure: true,
    }
}

pub fn login(out: &Outgoing) -> Answer {
    let body = parse(&out.body).ok();
    let email = body
        .as_ref()
        .and_then(|b| b.get("email"))
        .and_then(Json::as_str)
        .unwrap_or_default();
    let password = body
        .as_ref()
        .and_then(|b| b.get("password"))
        .and_then(Json::as_str)
        .unwrap_or_default();
    if email.is_empty() || password.is_empty() {
        return Answer::problem(
            422,
            "validation",
            "Email and password are required",
            "Send both `email` and `password`.",
            Vec::new(),
        );
    }
    let token = if out.token.is_empty() {
        "hb_prod_unset"
    } else {
        &out.token
    };
    let mut done = Answer::ok(
        200,
        176.0,
        &format!(
            r#"{{"token": {}, "token_type": "Bearer", "expires_in": 3600,
            "user": {{"id": "usr_2Kd81mQ", "email": {}, "name": "Maria Konstantinou", "role": "dispatcher"}}}}"#,
            quoted(token),
            quoted(email)
        ),
    );
    done.cookies.push(session_cookie(
        "s%3A8kQ2v1xN0f.7cHw",
        "Sat, 24 Oct 2026 14:05:00 GMT",
    ));
    done.cookies.push(Cookie {
        name: "harbor_csrf".into(),
        value: "c41b9e02a7d3".into(),
        domain: "api.harbor.dev".into(),
        path: "/v2".into(),
        expires: "Session".into(),
        http_only: false,
        secure: true,
    });
    done
}

pub fn search(target: &Target, route: &str) -> Answer {
    let Some(found) = ROUTES.iter().find(|r| r.0 == route) else {
        return not_found(&format!("There is no route {route}."));
    };
    let date = query(target, "date").unwrap_or("2026-10-18");
    let passengers = query(target, "passengers").unwrap_or("1");
    let Ok(passengers) = passengers.parse::<u32>() else {
        return Answer::problem(
            400,
            "bad-request",
            "Invalid query",
            &format!("`passengers` must be a whole number, not \"{passengers}\"."),
            Vec::new(),
        );
    };
    let vehicle = query(target, "vehicle").unwrap_or("none");
    let rows = sailings(found.0, date, passengers.clamp(1, 9), vehicle);
    list(rows, 318.0).with_field("currency", Json::Str("EUR".into()))
}

pub fn change_vehicle(out: &Outgoing, reference: &str) -> Answer {
    let length = parse(&out.body).ok().and_then(|b| {
        b.get("vehicle")
            .and_then(|v| v.get("length_m"))
            .and_then(Json::as_f64)
    });
    match length {
        Some(l) if l > 7.5 => Answer::problem(
            409,
            "conflict",
            "No space for that vehicle",
            "The 07:30 sailing has no deck space left for vehicles over 7.5 m.",
            Vec::new(),
        ),
        Some(l) => Answer::ok(
            200,
            228.0,
            &format!(
                r#"{{"reference": "{reference}", "vehicle": {{"type": "camper", "length_m": {l}}}, "fare_difference_eur": 46.0, "status": "confirmed"}}"#
            ),
        ),
        None => Answer::problem(
            422,
            "validation",
            "Your request is not valid",
            "`vehicle.length_m` is required.",
            Vec::new(),
        ),
    }
}

/// The fare engine times out the first time it is asked, as engines do after a deploy.
pub fn reprice(server: &ServerState) -> Answer {
    if !server.reprice_failed.swap(true, Ordering::Relaxed) {
        let mut failed = Answer::problem(
            500,
            "internal",
            "Internal Server Error",
            "The fare engine did not answer within 1,200 ms. No fares were changed.",
            Vec::new(),
        )
        .with_field(
            "trace_id",
            Json::Str("4bf92f3577b34da6a3ce929d0e0e4736".into()),
        );
        failed.work_ms = 1_210.0;
        return failed;
    }
    let mut done = Answer::ok(
        202,
        164.0,
        r#"{"job_id": "job_8f2c41", "status": "queued", "routes": 3, "estimated_seconds": 40}"#,
    );
    done.headers
        .push(("Location".into(), "/v2/admin/jobs/job_8f2c41".into()));
    done
}
