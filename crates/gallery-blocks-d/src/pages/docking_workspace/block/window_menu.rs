use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::dock::Dock;
use super::panel::PanelId;
use super::workspace::Workspace;

/// The Window menu: every panel with a check for whether it is open, and the commands that
/// gather floating and popped-out panels back into the dock.
#[component]
pub fn WindowMenu(ws: Workspace) -> impl IntoView {
    let dock = ws.dock;
    let no_floats = Signal::derive_local(move || dock.layout.with(|l| l.floats.is_empty()));
    let no_windows = Signal::derive_local(move || dock.layout.with(|l| l.popped.is_empty()));
    let dock_floats = move |()| {
        let floating: Vec<PanelId> = dock
            .layout
            .with_untracked(|l| l.floats.iter().flat_map(|f| f.stack.tabs.clone()).collect());
        for panel in floating {
            dock.dock_back(panel);
        }
    };

    view! {
        DropdownMenu {
            DropdownMenuTrigger(variant = ButtonVariant::Ghost, size = ButtonSize::Sm, class = "dockw-window-trigger") {
                "Window"
                Lucide(icon = lucide::CHEVRON_DOWN)
            }
            DropdownMenuContent(class = "dockw-menu") {
                MenuLabel {"Documents"}
                PanelItem(dock = dock, panel = PanelId::Scene)
                PanelItem(dock = dock, panel = PanelId::Script)
                MenuSeparator()
                MenuLabel {"Tool windows"}
                PanelItem(dock = dock, panel = PanelId::Explorer)
                PanelItem(dock = dock, panel = PanelId::Outline)
                PanelItem(dock = dock, panel = PanelId::Properties)
                PanelItem(dock = dock, panel = PanelId::Inspector)
                PanelItem(dock = dock, panel = PanelId::Console)
                PanelItem(dock = dock, panel = PanelId::Problems)
                PanelItem(dock = dock, panel = PanelId::Preview)
                PanelItem(dock = dock, panel = PanelId::Timeline)
                PanelItem(dock = dock, panel = PanelId::Layout)
                MenuSeparator()
                MenuItem(disabled = no_floats, on_select = UnsyncCallback::new(dock_floats)) {
                    Lucide(icon = lucide::PANEL_TOP_CLOSE)
                    "Dock floating panels"
                }
                MenuItem(disabled = no_windows, on_select = UnsyncCallback::new(move |()| dock.close_windows())) {
                    Lucide(icon = lucide::PICTURE_IN_PICTURE_2)
                    "Bring windows back"
                }
            }
        }
    }
}

/// A panel with a check while it is open, wherever that is. Checking it opens the panel where
/// it last was; unchecking closes it, or brings it back from its window.
#[component]
fn PanelItem(dock: Dock, panel: PanelId) -> impl IntoView {
    let open = Binding::controlled(
        Signal::derive_local(move || dock.is_open(panel)),
        move |on: bool| dock.set_open(panel, on),
    );
    let popped = move || dock.is_popped(panel).then(|| "true".to_owned());

    view! {
        MenuCheckboxItem(checked = open, close_on_select = false) {
            {panel.title()}
            text(class = "dockw-menu__note", attr:data-on = popped) {"window"}
        }
    }
}
