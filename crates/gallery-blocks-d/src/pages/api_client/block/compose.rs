use super::data::ENVIRONMENTS;
use super::env::{Lookup, lookup, resolve};
use super::outgoing::{Outgoing, query_pair};
use super::request::Snapshot;

/// What every request carries without being asked.
pub const USER_AGENT: &str = "HarborDesk/1.8.2 (zgui)";

/// The request `snap` describes, as it goes out in environment `env` at `now`: variables put
/// in, the auth turned into a header or a query parameter, unchecked lines left out.
pub fn outgoing(snap: &Snapshot, env: usize, now: i64) -> Outgoing {
    let def = &ENVIRONMENTS[env];
    let put = |text: &str| resolve(def, text);
    let mut url = put(&snap.url);
    let mut headers: Vec<(String, String)> = snap
        .headers
        .iter()
        .filter(|p| p.enabled && !p.key.is_empty())
        .map(|p| (p.key.clone(), put(&p.value)))
        .collect();
    if let Some((in_header, name, value)) = snap.auth.credential(put) {
        if in_header {
            headers.retain(|(n, _)| !n.eq_ignore_ascii_case(&name));
            headers.push((name, value));
        } else {
            let join = if url.contains('?') { '&' } else { '?' };
            url = format!("{url}{join}{}", query_pair(&name, &value));
        }
    }
    if !headers
        .iter()
        .any(|(n, _)| n.eq_ignore_ascii_case("User-Agent"))
    {
        headers.push(("User-Agent".into(), USER_AGENT.into()));
    }
    let body = if snap.method.has_body() {
        put(&snap.body)
    } else {
        String::new()
    };
    let secret = |name: &str| match lookup(def, name) {
        Lookup::Value(v) => v.to_owned(),
        _ => String::new(),
    };
    Outgoing {
        method: snap.method,
        url,
        headers,
        body,
        env,
        token: secret("token"),
        admin_key: secret("admin_key"),
        now,
    }
}
