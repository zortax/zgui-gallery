use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::dock::Dock;
use super::dock_field::DockFieldProps;
use super::keys::dock_key;
use super::presets::Preset;
use super::status_bar::StatusBarProps;
use super::studio::Studio;
use super::toolbar::ToolbarProps;
use super::workspace::Workspace;

/// A docking workspace in the manner of JetBrains IDEs, Visual Studio and Unity: tabbed panels in
/// nested splits that can be dragged onto each other, split, floated, maximised and popped out
/// into windows of their own, with layout presets and the layout itself as JSON.
///
/// The toolbar and the status bar are fixed rows; everything that moves happens in the dock
/// between them, where every stack is absolutely placed from the layout.
#[component]
pub fn DockingWorkspace() -> impl IntoView {
    install_stylesheet("block-docking-workspace", include_str!("block.css"));
    let ws = Workspace {
        dock: Dock::new(Preset::Default),
        studio: Studio::new(),
    };
    let dock = ws.dock;

    // Escape and the layout keys work wherever the focus is, also before anything has it: a
    // window shortcut routes keys nothing else took to this element for as long as it is held.
    let root = NodeRef::new();
    let shortcut = RenderEffect::new(move |previous: Option<Option<WindowShortcut>>| {
        drop(previous);
        root.get();
        root.window_shortcut()
    });
    on_cleanup_local(move || {
        drop(shortcut);
        // Pop-out windows show this block's panels, so they go with it.
        dock.windows
            .try_with_value(|w| w.iter().for_each(|(_, handle)| handle.close()));
    });
    let dragging = move || dock.drag.with(Option::is_some).then(|| "true".to_owned());

    view! {
        column(
            node_ref = root,
            class = "dockw",
            attr:data-dragging = dragging,
            on:key_down = move |ev| {
                if dock_key(ws, &ev.key, ev.modifiers) {
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            }
        ) {
            Toolbar(ws = ws)
            DockField(ws = ws)
            StatusBar(ws = ws)
        }
    }
}
