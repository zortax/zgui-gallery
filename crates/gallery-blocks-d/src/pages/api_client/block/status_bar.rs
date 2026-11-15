use zgui::prelude::*;
use zgui::{component, view};

use super::env::Lookup;
use super::response::millis;
use super::workspace::Workspace;

/// The environment and its host, the protocol, and the last answer.
///
/// The items on the left share one wrapping line of fixed height that clips, so where the
/// pane is narrow the last ones wrap onto a line nobody sees and go whole, never cut. The
/// count of requests sent sits apart on the right, in a slot sized for four digits.
#[component]
pub fn StatusBar(ws: Workspace) -> impl IntoView {
    let env = ws.env;
    let host = move || match env.lookup("base_url") {
        Lookup::Value(url) => url
            .split("://")
            .nth(1)
            .unwrap_or(url)
            .split('/')
            .next()
            .unwrap_or(url)
            .to_owned(),
        _ => "no base URL".to_owned(),
    };
    let last = move || {
        ws.history.entries.with(|e| {
            e.last().map_or_else(
                || "Nothing sent yet".to_owned(),
                |e| {
                    format!(
                        "Last: {} · {} at {}",
                        e.response.status,
                        millis(e.response.time_ms()),
                        e.at
                    )
                },
            )
        })
    };
    let token = move || match env.lookup("token") {
        Lookup::Value(_) => "Token set".to_owned(),
        _ => "No token".to_owned(),
    };
    let missing =
        move || (!matches!(env.lookup("token"), Lookup::Value(_))).then(|| "true".to_owned());
    let sent = move || {
        let n = ws.history.entries.with(Vec::len);
        format!("{n} sent")
    };

    view! {
        row(class = "apic-status-bar", a11y:role = {Role::Status}) {
            row(class = "apic-status-bar__items") {
                row(class = "apic-status-bar__item apic-status-bar__env") {
                    box(class = "apic-env__dot", attr:data-tone = move || Some(env.def().tone.to_owned()))
                    text {{move || env.def().name}}
                }
                text(class = "apic-status-bar__item") {{host}}
                text(class = "apic-status-bar__item apic-status-bar__token", attr:data-missing = missing) {{token}}
                text(class = "apic-status-bar__item") {{last}}
                text(class = "apic-status-bar__item") {"Proxy off"}
                text(class = "apic-status-bar__item") {"SSL verification on"}
            }
            text(class = "apic-status-bar__sent") {{sent}}
        }
    }
}
