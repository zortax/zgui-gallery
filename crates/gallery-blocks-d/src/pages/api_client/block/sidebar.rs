use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::collection_tree::CollectionTreeProps;
use super::data::{COLLECTION, REQUESTS};
use super::env_select::EnvSelectProps;
use super::env_vars::EnvVarsProps;
use super::workspace::Workspace;

/// The collection: its name, the environment, the tree of requests and the environment's
/// variables.
#[component]
pub fn Sidebar(ws: Workspace) -> impl IntoView {
    let tree = ws.tree;
    let all_closed = Signal::derive_local(move || tree.open.with(|o| o.is_empty()));

    view! {
        column(class = "apic-side") {
            row(class = "apic-side__head") {
                box(class = "apic-side__logo") { Lucide(icon = lucide::SHIP) }
                column(class = "apic-side__title") {
                    text(class = "apic-side__name") {{COLLECTION}}
                    text(class = "apic-side__meta") {{format!("{} requests · REST · v2", REQUESTS.len())}}
                }
            }
            EnvSelect(ws = ws)
            row(class = "apic-pane-head") {
                text(class = "apic-pane-head__title") {"Requests"}
                spacer()
                Tooltip {
                    TooltipTrigger {
                        Button(
                            variant = ButtonVariant::Ghost,
                            size = ButtonSize::IconXs,
                            class = "apic-side__collapse",
                            disabled = all_closed,
                            a11y:label = "Collapse all folders",
                            on:click = move |_| tree.open.set(Default::default())
                        ) {
                            Lucide(icon = lucide::CHEVRONS_DOWN_UP)
                        }
                    }
                    TooltipContent {"Collapse all folders"}
                }
            }
            CollectionTree(ws = ws)
            EnvVars(ws = ws)
        }
    }
}
