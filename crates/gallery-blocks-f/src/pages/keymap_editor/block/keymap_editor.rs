use zgui::prelude::*;
use zgui::{component, view};

use super::keyboard_pane::KeyboardPaneProps;
use super::keymap::{HEAD_H, Keymap, ROW_H};
use super::message_line::MessageLineProps;
use super::table::TableProps;
use super::title_bar::TitleBarProps;
use super::toolbar::ToolbarProps;

/// A keyboard shortcuts editor in the manner of VS Code's, under a drawn keyboard in the manner
/// of a keyboard configurator: keys light up as they are pressed and are tinted by what they
/// run, and every keybinding of a code editor's hundred and fifty commands can be searched by
/// name or by keystroke, re-recorded in place, removed, reset and undone.
#[component]
pub fn KeymapEditor() -> impl IntoView {
    install_stylesheet("block-keymap-editor", include_str!("block.css"));
    let keymap = Keymap::new();
    let root = NodeRef::new();
    keymap.follow_focus(root);
    let px = |v: f32| Some(format!("{v}px"));

    view! {
        column(
            node_ref = root,
            class = "keymap",
            var:--keymap-row = {px(ROW_H)},
            var:--keymap-head = {px(HEAD_H)},
            // Every key pressed anywhere in the block lights its key on the drawn keyboard. The
            // listeners run on the way down, before whatever has the focus handles the key and
            // perhaps stops it, and they never stop it themselves.
            on:key_down:capture = move |ev| keymap.note_key(ev, ev.modifiers, true),
            on:key_up:capture = move |ev| keymap.note_key(ev, ev.modifiers, false)
        ) {
            TitleBar(keymap = keymap)
            KeyboardPane(keymap = keymap)
            Toolbar(keymap = keymap)
            Table(keymap = keymap)
            MessageLine(keymap = keymap)
        }
    }
}
