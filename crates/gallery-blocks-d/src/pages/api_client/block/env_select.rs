use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::ENVIRONMENTS;
use super::workspace::Workspace;

/// Which environment requests are sent in. Each has a coloured dot, red for production, so the
/// one in use is never a surprise.
#[component]
pub fn EnvSelect(ws: Workspace) -> impl IntoView {
    let env = ws.env;
    let value = Binding::controlled(
        Signal::derive_local(move || env.active.get().to_string()),
        move |chosen: String| {
            if let Ok(index) = chosen.parse::<usize>() {
                env.active.set(index.min(ENVIRONMENTS.len() - 1));
            }
        },
    );

    view! {
        row(class = "apic-env") {
            Select(value = value) {
                SelectTrigger(size = SelectTriggerSize::Sm, label = "Environment", class = "apic-env__trigger") {
                    box(class = "apic-env__dot", attr:data-tone = move || Some(env.def().tone.to_owned()))
                    SelectValue()
                }
                SelectContent(class = "apic-env__list") {
                    SelectLabel {"Environments"}
                    EnvItems()
                }
            }
        }
    }
}

/// The environments, each with its dot. Built inside the list, which is rebuilt each time it
/// opens.
#[component]
fn EnvItems() -> impl IntoView {
    ENVIRONMENTS
        .iter()
        .enumerate()
        .map(|(i, def)| {
            view! {
                SelectItem(value = i.to_string(), text = def.name, class = "apic-env__item") {
                    box(class = "apic-env__dot", attr:data-tone = def.tone)
                    text {{def.name}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>()
}
