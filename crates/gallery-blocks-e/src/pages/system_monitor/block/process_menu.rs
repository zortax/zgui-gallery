use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::monitor::Monitor;

/// The context menu of the process table.
///
/// One menu serves every row. A secondary press on a row selects it before the menu opens, so
/// the menu acts on the selected process. The menu is anchored to the rows' container rather
/// than to a row, so it stays where it opened while the live sort slides the rows under it.
#[component]
pub fn ProcessMenu(monitor: Monitor, children: Children) -> impl IntoView {
    // The menu's content is rebuilt each time it opens, so what it captures must be `Copy`.
    let clipboard = StoredValue::new_local(try_use_clipboard());
    let none = Signal::derive_local(move || monitor.selected.get().is_none());
    let stopped = move || {
        monitor
            .selected
            .get()
            .is_some_and(|pid| monitor.is_stopped(pid))
    };
    let stop_icon = Signal::derive_local(move || {
        if stopped() {
            lucide::PLAY
        } else {
            lucide::PAUSE
        }
    });
    let copy_pid = move |pid: u32| {
        clipboard.with_value(|clipboard| {
            if let Some(clipboard) = clipboard {
                clipboard.set_text(ClipboardKind::Standard, pid.to_string());
            }
        });
    };

    view! {
        ContextMenu {
            ContextMenuTrigger(class = "sysmon-table__menu-area") {{children.into_view_once()}}
            ContextMenuContent(class = "sysmon-menu") {
                MenuItem(disabled = none, on_select = on_selected(monitor, move |pid| monitor.toggle_stopped(pid))) {
                    Lucide(icon = stop_icon)
                    text {{move || if stopped() { "Continue" } else { "Stop" }}}
                }
                MenuItem(
                    disabled = none,
                    destructive = true,
                    shortcut = "Del",
                    on_select = on_selected(monitor, move |pid| monitor.ask_end(pid))
                ) {
                    Lucide(icon = lucide::OCTAGON_X)
                    "End process…"
                }
                MenuSeparator()
                MenuItem(disabled = none, on_select = on_selected(monitor, copy_pid)) {
                    Lucide(icon = lucide::COPY)
                    "Copy process ID"
                }
            }
        }
    }
}

/// A menu action on the selected process.
fn on_selected(monitor: Monitor, act: impl Fn(u32) + 'static) -> UnsyncCallback<()> {
    UnsyncCallback::new(move |()| {
        if let Some(pid) = monitor.selected.get_untracked() {
            act(pid);
        }
    })
}
