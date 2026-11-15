use zgui::prelude::*;
use zgui::{component, view};

use super::env::Lookup;
use super::workspace::Workspace;

/// The active environment's variables, one fixed row each. A value that is not set reads as
/// such, in the warning colour, at the same height.
#[component]
pub fn EnvVars(ws: Workspace) -> impl IntoView {
    let env = ws.env;
    let rows = (0..3)
        .map(|i| {
            let name = move || env.def().vars[i].0;
            let value = move || match env.lookup(name()) {
                Lookup::Value(v) => v.to_owned(),
                _ => "not set".to_owned(),
            };
            let unset = move || {
                (!matches!(env.lookup(name()), Lookup::Value(_))).then(|| "true".to_owned())
            };
            view! {
                row(class = "apic-vars__row", attr:data-unset = unset) {
                    text(class = "apic-vars__name") {{move || format!("{{{{{}}}}}", name())}}
                    text(class = "apic-vars__value") {{value}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "apic-vars", a11y:role = {Role::List}, a11y:label = "Environment variables") {
            row(class = "apic-pane-head") {
                text(class = "apic-pane-head__title") {"Variables"}
                spacer()
                text(class = "apic-vars__env") {{move || env.def().name}}
            }
            {rows}
        }
    }
}
