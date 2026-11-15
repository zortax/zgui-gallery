use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::panel::PanelId;
use super::tree::NodeId;
use super::workspace::Workspace;

/// The "…" menu of a stack, acting on the panel it shows. Float and Dock are both listed and
/// only the one that applies is enabled, so the menu has the same items wherever it is opened.
#[component]
pub fn StackMenu(ws: Workspace, id: NodeId) -> impl IntoView {
    let dock = ws.dock;
    let showing = move || {
        dock.layout
            .with_untracked(|l| l.stack(id).map(|s| s.active))
    };
    let floating = Signal::derive_local(move || dock.layout.with(|l| l.floating(id)));
    let docked = Signal::derive_local(move || !floating.get());
    let alone = Signal::derive_local(move || {
        dock.layout
            .with(|l| l.stack(id).is_none_or(|s| s.tabs.len() < 2))
    });
    let no_windows = Signal::derive_local(move || !dock.can_pop_out());
    let act = move |run: fn(Workspace, PanelId)| {
        UnsyncCallback::new(move |()| {
            if let Some(panel) = showing() {
                run(ws, panel);
            }
        })
    };

    view! {
        DropdownMenu {
            DropdownMenuTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "dockw-more",
                a11y:label = "Panel options",
                on:pointer_down = move |ev| ev.stop_propagation()
            ) {
                Lucide(icon = lucide::ELLIPSIS)
            }
            DropdownMenuContent(class = "dockw-menu", placement = Placement::new(Side::Bottom, Align::End)) {
                MenuItem(disabled = floating, on_select = act(|ws, p| ws.dock.float(p))) {
                    Lucide(icon = lucide::APP_WINDOW)
                    "Float"
                }
                MenuItem(disabled = docked, on_select = act(|ws, p| ws.dock.dock_back(p))) {
                    Lucide(icon = lucide::PANEL_TOP_CLOSE)
                    "Dock"
                }
                MenuItem(disabled = no_windows, on_select = act(|ws, p| ws.pop_out(p))) {
                    Lucide(icon = lucide::PICTURE_IN_PICTURE_2)
                    "Pop out to window"
                }
                MenuSeparator()
                MenuItem(shortcut = "Delete", on_select = act(|ws, p| ws.dock.close(p))) {
                    Lucide(icon = lucide::X)
                    "Close"
                }
                MenuItem(disabled = alone, on_select = act(|ws, p| ws.dock.close_others(p))) {
                    Lucide(icon = lucide::COPY_X)
                    "Close others"
                }
            }
        }
    }
}
