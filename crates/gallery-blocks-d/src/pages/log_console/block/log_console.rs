use core::time::Duration;

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::view::time::IntervalHandle;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

use super::console::Console;
use super::detail_pane::DetailPaneProps;
use super::level_bar::LevelBarProps;
use super::log_list::LogListProps;
use super::sources::SourcesProps;
use super::status_bar::StatusBarProps;
use super::stream::TICK_US;
use super::toolbar::ToolbarProps;

/// A journal viewer: the sources on the left, the streaming log in the middle, the selected
/// entry's fields below it.
#[component]
pub fn LogConsole() -> impl IntoView {
    install_stylesheet("block-log-console", include_str!("block.css"));
    let console = Console::new();

    // New lines are read four times a second. Reading a journal is periodic work, not
    // animation, so a timer is right for it; dropping the handle with the component stops it.
    let stream = StoredValue::new_local(None::<IntervalHandle>);
    stream.set_value(Some(set_interval(
        Duration::from_micros(TICK_US),
        move || console.tick(),
    )));

    // The list opens on its newest line, and keeps to it when the entry pane's divider changes
    // its height while it follows. The effect waits for the list's container to be bound, which
    // reading the node handle tracks, and runs again whenever the observed size changes.
    let port_size = console.port.observe_border_size();
    let pinned = RenderEffect::new(move |_: Option<()>| {
        port_size.track();
        if console.port.get().is_some() && console.following.get_untracked() {
            console.stick();
        }
    });
    on_cleanup_local(move || drop(pinned));

    // Ctrl+F reaches the search field from anywhere, also before anything has focus: a window
    // shortcut routes the key to this element for as long as the registration is held.
    let root = NodeRef::new();
    let shortcut = RenderEffect::new(move |previous: Option<Option<WindowShortcut>>| {
        drop(previous);
        root.get();
        root.window_shortcut()
    });
    on_cleanup_local(move || drop(shortcut));

    view! {
        column(
            node_ref = root,
            class = "logcon",
            on:key_down = move |ev| {
                let find = ev.modifiers.control()
                    && ev.key.as_str().is_some_and(|key| key.eq_ignore_ascii_case("f"));
                if find {
                    console.search.focus();
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            }
        ) {
            Toolbar(console = console)
            LevelBar(console = console)
            row(class = "logcon__body") {
                Sources(console = console)
                ResizablePanelGroup(
                    direction = Orientation::Vertical,
                    label = "Log and entry",
                    class = "logcon__split"
                ) {
                    ResizablePanel(default_size = 64.0, min_size = 30.0, label = "Log") {
                        LogList(console = console)
                    }
                    ResizableHandle(label = "Resize the entry pane")
                    ResizablePanel(default_size = 36.0, min_size = 22.0, max_size = 62.0, label = "Entry") {
                        DetailPane(console = console)
                    }
                }
            }
            StatusBar(console = console)
        }
    }
}
