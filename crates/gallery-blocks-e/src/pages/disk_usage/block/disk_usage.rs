use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::browser::BrowserProps;
use super::delete_dialog::DeleteDialogProps;
use super::drag_ghost::DragGhostProps;
use super::start_screen::StartScreenProps;
use super::status_bar::StatusBarProps;
use super::title_bar::TitleBarProps;
use super::usage::{Phase, Usage};

/// A disk usage analyser: pick a volume, watch the scan build a treemap, drill into folders,
/// and gather what to delete in a collector.
#[component]
pub fn DiskUsage() -> impl IntoView {
    install_stylesheet("block-disk-usage", include_str!("block.css"));
    let usage = Usage::new();

    // Backspace and Alt+↑ go up, Alt+← goes back, Escape drops a drag, also before anything in
    // the block has focus: a window shortcut routes unfocused keys to the root. The guard is
    // renewed whenever the root is bound, and dropped with the component.
    let shortcut = StoredValue::new_local(None::<WindowShortcut>);
    let register = RenderEffect::new(move |_| {
        if usage.root.get().is_some() {
            shortcut.set_value(usage.root.window_shortcut());
        }
    });
    on_cleanup_local(move || drop(register));

    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if usage.phase.get_untracked() == Phase::Choose {
            return;
        }
        let alt = ev.modifiers.alt();
        match &ev.key {
            Key::Named(NamedKey::Backspace) => usage.up(),
            Key::Named(NamedKey::ArrowUp) if alt => usage.up(),
            Key::Named(NamedKey::ArrowLeft) if alt => usage.back(),
            Key::Named(NamedKey::Escape) if usage.drag.with_untracked(Option::is_some) => {
                usage.cancel_drag()
            }
            _ => return,
        }
        ev.prevent_default();
        ev.stop_propagation();
    };

    view! {
        column(
            class = "dusage",
            node_ref = usage.root,
            tabindex = Focus::Programmatic,
            on:key_down = on_key,
            on:pointer_move = move |ev| usage.pointer_moved(ev),
            on:pointer_up = move |ev| usage.pointer_released(ev),
            on:pointer_cancel = move |ev| usage.pointer_cancelled(ev)
        ) {
            TitleBar(usage = usage)
            box(class = "dusage__body") {
                Browser(usage = usage)
                StartScreen(usage = usage)
            }
            StatusBar(usage = usage)
            DragGhost(usage = usage)
            DeleteDialog(usage = usage)
        }
    }
}
