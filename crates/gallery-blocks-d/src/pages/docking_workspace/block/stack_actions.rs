use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::stack_menu::StackMenuProps;
use super::tree::NodeId;
use super::workspace::Workspace;

/// Maximise or restore, and the stack's menu. Both are always there; on a floating stack
/// maximising does not apply, so the button is disabled rather than gone.
#[component]
pub fn StackActions(ws: Workspace, id: NodeId) -> impl IntoView {
    let dock = ws.dock;
    let big = move || dock.layout.with(|l| l.maximized == Some(id));
    let floating = Signal::derive_local(move || dock.layout.with(|l| l.floating(id)));
    let icon = Signal::derive_local(move || {
        if big() {
            lucide::MINIMIZE_2
        } else {
            lucide::MAXIMIZE_2
        }
    });
    let tip = move || if big() { "Restore" } else { "Maximize" };

    view! {
        row(class = "dockw-strip__actions") {
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconXs,
                        class = "dockw-max",
                        disabled = floating,
                        a11y:label = tip,
                        on:pointer_down = move |ev| ev.stop_propagation(),
                        on:click = move |_| dock.toggle_maximize(id)
                    ) {
                        Lucide(icon = icon)
                    }
                }
                TooltipContent {
                    row(class = "dockw-tip") {
                        text {{tip}}
                        Kbd {"Ctrl+Shift+F12"}
                    }
                }
            }
            StackMenu(ws = ws, id = id)
        }
    }
}
