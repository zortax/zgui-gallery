use gallery_kit::code::languages;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_editor::{EditorConfig, EditorEvent, EditorHandle, EditorProps};

use super::workspace::Workspace;

/// `menu.rs` in an editor over the studio's one `Document`, so the same file popped out into a
/// window is the same buffer: an edit in either is the edit. An edit marks the tab; Ctrl+S
/// saves.
#[component]
pub fn ScriptView(ws: Workspace) -> impl IntoView {
    let studio = ws.studio;
    let document = studio.script.get_value();
    let ready = move |editor: EditorHandle| {
        if studio.editor.with_value(Option::is_none) {
            studio.editor.set_value(Some(editor));
        }
    };
    let edited = move |event: EditorEvent| {
        if matches!(event, EditorEvent::Edited { .. }) && !studio.dirty.get_untracked() {
            studio.dirty.set(true);
        }
    };
    let config = EditorConfig {
        blink: false,
        ..EditorConfig::default()
    };

    view! {
        column(class = "dockw-pane dockw-script") {
            Editor(
                class = "dockw-code",
                document = document,
                config = config,
                language = "rust",
                registry = languages(),
                autofocus = false,
                on_ready = Box::new(ready) as Box<dyn Fn(EditorHandle)>,
                on_event = Box::new(edited) as Box<dyn Fn(EditorEvent)>
            )
        }
    }
}
