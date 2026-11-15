use zgui::prelude::*;
use zgui::{component, view};
use zgui_editor::{EditorConfig, EditorEvent, EditorHandle, EditorProps, GutterMode, KeyFilter};

use super::highlight::paint;
use super::queries::QueryTab;
use super::workbench::Workbench;

/// The editor of one console, over the console's own `Document`.
///
/// The key filter hears every key before the editor's keymap: Ctrl+Enter runs, Ctrl+Shift+E
/// explains, Ctrl+S saves, and every other key edits. Each edit recolours the text and takes
/// the last error's squiggle away, since the range it marked no longer means what it did.
#[component]
pub fn ConsoleEditor(bench: Workbench, tab: QueryTab) -> impl IntoView {
    let queries = bench.queries;
    let id = tab.id;
    let on_key: KeyFilter = Box::new(move |event, modifiers, _| {
        let letter = |c: &str| matches!(&event.key_without_modifiers, Key::Character(k) if k.eq_ignore_ascii_case(c));
        let enter = matches!(event.key, Key::Named(NamedKey::Enter));
        match (modifiers.control(), modifiers.shift()) {
            (true, false) if enter => bench.run(false),
            (true, true) if letter("e") => bench.run(true),
            (true, false) if letter("s") => queries.save(id),
            _ => return false,
        }
        true
    });
    let on_event = move |event: EditorEvent| {
        if matches!(event, EditorEvent::Edited { .. }) {
            queries.edits.update(|n| *n += 1);
            if let Some(editor) = queries.editor_untracked(id) {
                paint(&editor, false);
                editor.clear_decorations("diagnostics");
                editor.clear_gutter_marks("diagnostics");
            }
        }
    };
    let on_ready = move |editor: EditorHandle| {
        paint(&editor, true);
        queries.register(id, editor);
    };
    on_cleanup_local(move || queries.unregister(id));
    let config = EditorConfig {
        gutter: GutterMode::Absolute,
        scrolloff: 2,
        ..EditorConfig::default()
    };
    let on = |yes: bool| yes.then(|| "true".to_owned());

    view! {
        box(class = "sqlw-editor-pane", attr:data-on = move || on(queries.active.get() == id)) {
            Editor(
                class = "sqlw-editor",
                document = tab.document.clone(),
                config = config,
                autofocus = false,
                on_key = on_key,
                on_event = Box::new(on_event) as Box<dyn Fn(EditorEvent)>,
                on_ready = Box::new(on_ready) as Box<dyn Fn(EditorHandle)>
            )
        }
    }
}
