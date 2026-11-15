use zgui::prelude::*;
use zgui::{component, view};

use super::data::ENVIRONMENTS;
use super::env::{Lookup, lookup};
use super::url_field::Hovered;
use super::workspace::Workspace;

/// What the variable under the pointer stands for: in the active environment first, then in
/// every environment, so a value missing from production is seen before it is sent there.
#[component]
pub fn VarCard(ws: Workspace, hovered: Hovered) -> impl IntoView {
    let env = ws.env;
    let name = move || hovered.with(|h| h.as_ref().map(|(_, n)| n.clone()).unwrap_or_default());
    let status = move || {
        let def = env.def();
        match env.lookup(&name()) {
            Lookup::Value(_) => format!("Defined in {}", def.name),
            Lookup::Unset => format!("Not set in {}", def.name),
            Lookup::Unknown => "Not defined in any environment".to_owned(),
        }
    };
    let state = move || match env.lookup(&name()) {
        Lookup::Value(_) => "set",
        Lookup::Unset => "unset",
        Lookup::Unknown => "unknown",
    };
    let rows = ENVIRONMENTS
        .iter()
        .enumerate()
        .map(|(i, def)| {
            let value = move || match lookup(def, &name()) {
                Lookup::Value(v) => v.to_owned(),
                Lookup::Unset => "not set".to_owned(),
                Lookup::Unknown => "—".to_owned(),
            };
            let on = move || (env.active.get() == i).then(|| "true".to_owned());
            view! {
                row(class = "apic-varcard__row", attr:data-active = on) {
                    box(class = "apic-env__dot", attr:data-tone = def.tone)
                    text(class = "apic-varcard__env") {{def.name}}
                    text(class = "apic-varcard__value") {{value}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "apic-varcard__body", attr:data-state = move || Some(state().to_owned())) {
            row(class = "apic-varcard__head") {
                text(class = "apic-varcard__name") {{move || format!("{{{{{}}}}}", name())}}
                text(class = "apic-varcard__status") {{status}}
            }
            column(class = "apic-varcard__rows") {
                {rows}
            }
        }
    }
}
