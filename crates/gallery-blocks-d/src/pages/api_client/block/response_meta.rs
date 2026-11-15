use zgui::prelude::*;
use zgui::{component, view};

use super::response::{bytes, millis};
use super::viewer::Viewer;
use super::workspace::Workspace;

/// The status, the time and the size, each in a slot of its own.
///
/// The status slot is sized for "422 Unprocessable Content" and holds the badge at its end;
/// time and size are tabular and sized in `ch` for their longest forms. While the request is
/// out, the time slot counts up in the same cell, and the status dims with the panels.
#[component]
pub fn ResponseMeta(ws: Workspace, viewer: Viewer) -> impl IntoView {
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let response = viewer.response;
    let sending = move || ws.sender.is_sending(ws.active.get());
    let status = move || response.with(|r| r.as_ref().map(|r| r.status_text()).unwrap_or_default());
    let tone = move || response.with(|r| r.as_ref().map(|r| r.tone().to_owned()));
    let time = move || {
        response.with(|r| {
            r.as_ref()
                .map(|r| millis(r.time_ms()))
                .unwrap_or_else(|| "—".into())
        })
    };
    let size = move || {
        response.with(|r| {
            r.as_ref()
                .map(|r| bytes(r.size()))
                .unwrap_or_else(|| "—".into())
        })
    };
    let elapsed = move || {
        format!(
            "{:.1} s",
            ws.sender.elapsed(ws.active.get()) as f64 / 1000.0
        )
    };

    view! {
        row(class = "apic-meta", a11y:role = {Role::Status}) {
            box(class = "apic-meta__status apic-dim") {
                text(class = "apic-status", attr:data-tone = tone, attr:data-on = move || on(response.with(Option::is_some))) {{status}}
            }
            box(class = "apic-swap apic-meta__time") {
                text(class = "apic-face", attr:data-on = move || on(!sending())) {{time}}
                text(class = "apic-face apic-meta__live", attr:data-on = move || on(sending())) {{elapsed}}
            }
            text(class = "apic-meta__size apic-dim") {{size}}
        }
    }
}
