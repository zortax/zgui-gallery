use zgui::prelude::*;
use zgui::{component, view};

use super::data::ENVIRONMENTS;
use super::history::HistoryEntry;
use super::response::millis;
use super::workspace::Workspace;

/// One send: method and name, the URL it went to, its status, time and when.
#[component]
pub fn HistoryItem(
    ws: Workspace,
    entry: HistoryEntry,
    open: RwSignal<bool, LocalStorage>,
) -> impl IntoView {
    let name = ws.request(entry.request).name();
    let method = entry.snapshot.method;
    let response = entry.response.clone();
    let env = &ENVIRONMENTS[entry.env];
    let label = format!(
        "{} {name}, {}, {}, {}",
        method.as_str(),
        response.status_text(),
        millis(response.time_ms()),
        entry.at
    );
    let restore = entry.clone();

    view! {
        control(
            class = "apic-hist",
            a11y:role = {Role::ListItem},
            a11y:label = label,
            tabindex = Focus::Sequential,
            on:click = move |_| {
                open.set(false);
                ws.restore(&restore);
            },
            on:key_down = {
                let restore = entry.clone();
                move |ev| {
                    if matches!(ev.key, Key::Named(NamedKey::Enter | NamedKey::Space)) {
                        open.set(false);
                        ws.restore(&restore);
                        ev.prevent_default();
                    }
                }
            }
        ) {
            text(class = "apic-chip", attr:data-method = method.tone()) {{method.short()}}
            column(class = "apic-hist__text") {
                text(class = "apic-hist__name") {{name}}
                text(class = "apic-hist__url") {{entry.url.clone()}}
            }
            column(class = "apic-hist__meta") {
                text(class = "apic-status apic-status--small", attr:data-tone = response.tone(), attr:data-on = "true") {{response.status.to_string()}}
                row(class = "apic-hist__when") {
                    box(class = "apic-env__dot", attr:data-tone = env.tone)
                    text {{format!("{} · {}", millis(response.time_ms()), entry.at)}}
                }
            }
        }
    }
}
