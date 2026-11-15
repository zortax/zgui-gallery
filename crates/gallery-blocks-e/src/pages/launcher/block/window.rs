use zgui::prelude::*;
use zgui::{component, view};

use super::clipboard_panel::ClipboardPanelProps;
use super::emoji_panel::EmojiPanelProps;
use super::footer::FooterProps;
use super::preview_pane::PreviewPaneProps;
use super::root_panel::RootPanelProps;
use super::search_bar::SearchBarProps;
use super::state::{Mode, Runner};

/// The launcher's window. It has one fixed size whatever it finds: the results scroll inside
/// it, and the three modes' panels share one cell beside a preview pane of fixed width.
///
/// It is always mounted. Escape and a press on the desktop scale and fade it away, and it
/// comes back from the same place, so it never moves.
#[component]
pub fn LauncherWindow(runner: Runner) -> impl IntoView {
    // Escape and Ctrl+K work wherever the focus is in the window, the field included; the
    // field handles the keys that move the selection. Both stop here, so an app-wide Ctrl+K
    // listening further up, on the way back from the target, never sees them.
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        let k = ev.key.as_str().is_some_and(|k| k.eq_ignore_ascii_case("k"));
        if matches!(ev.key, Key::Named(NamedKey::Escape)) {
            runner.escape();
        } else if ev.modifiers.control() && k {
            runner.toggle_actions();
        } else {
            return;
        }
        ev.prevent_default();
        ev.stop_propagation();
    };
    let shown = |mode: Mode| move || Some((runner.mode.get() == mode).to_string());

    view! {
        column(
            class = "launcher-window",
            attr:data-open = move || Some(runner.open.get().to_string()),
            a11y:role = {Role::Dialog},
            a11y:label = "Launcher",
            on:key_down = on_key
        ) {
            SearchBar(runner = runner)
            row(class = "launcher-body") {
                box(class = "launcher-panels") {
                    box(class = "launcher-panel", attr:data-shown = shown(Mode::Root)) {
                        RootPanel(runner = runner)
                    }
                    box(class = "launcher-panel", attr:data-shown = shown(Mode::Emoji)) {
                        EmojiPanel(runner = runner)
                    }
                    box(class = "launcher-panel", attr:data-shown = shown(Mode::Clipboard)) {
                        ClipboardPanel(runner = runner)
                    }
                }
                PreviewPane(runner = runner)
            }
            Footer(runner = runner)
        }
    }
}
