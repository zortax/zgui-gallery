use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

#[component]
pub fn TooltipControlled() -> impl IntoView {
    let hint = RwSignal::new_local(false);
    let last_change = RwSignal::new_local(None::<bool>);
    let switch = NodeRef::new();

    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Switch(checked = hint, node_ref = switch, class = "tooltip-ctl-switch")
                Label(control = switch) {"Show the onboarding hint"}
            }
            row(class = "doc-row") {
                Tooltip(
                    open = hint,
                    on_open_change = UnsyncCallback::new(move |open: bool| {
                        last_change.set(Some(open));
                    })
                ) {
                    TooltipTrigger {
                        Button {
                            Lucide(icon = lucide::CIRCLE_PLUS)
                            "New project"
                        }
                    }
                    TooltipContent(placement = Placement::new(Side::Right, Align::Center)) {
                        "Start here: create your first project"
                    }
                }
                Badge(variant = BadgeVariant::Outline) {
                    {move || match last_change.get() {
                        Some(open) => format!("on_open_change({open})"),
                        None => "on_open_change: not called".to_owned(),
                    }}
                }
            }
        }
    }
}
