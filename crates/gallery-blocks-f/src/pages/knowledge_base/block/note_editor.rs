use gallery_kit::code::languages;
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_editor::{
    Decoration, EditorConfig, EditorEvent, EditorHandle, EditorProps, GutterMode, KeyFilter,
    UnderlineStyle,
};

use super::kb::Kb;
use super::keys::shortcut;
use super::nav::reveal;
use super::scan;

/// The editor of the open note. Another note builds a new editor over that note's `Document`,
/// which keeps the note's text and undo history while it is not shown.
#[component]
pub fn NoteEditor(kb: Kb) -> impl IntoView {
    view! {
        box(class = "kb-editor-host") {
            {{move || {
                let id = kb.active.get();
                view! { ActiveEditor(kb = kb, id = id) }
            }}}
        }
    }
}

/// Paints every wiki link of the text: a band behind a link to a note, a dashed line under a
/// link to a title no note has. Each colour is a custom property, so it follows the theme.
fn paint_links(kb: Kb, editor: &EditorHandle, text: &str) {
    let marks = scan::wiki_refs(text)
        .into_iter()
        .map(|link| match kb.resolve(&link.target) {
            Some(_) => Decoration::background(link.range, "kb-link-band"),
            None => Decoration::underline(link.range, UnderlineStyle::Dashed, "kb-link-missing"),
        })
        .collect();
    editor.set_decorations("wiki-links", marks);
}

#[component]
fn ActiveEditor(kb: Kb, id: Option<u32>) -> impl IntoView {
    let Some(doc) = id.and_then(|id| kb.doc(id)) else {
        return AnyView::new(view! { box(class = "kb-editor-none") });
    };
    let id = id.unwrap_or_default();
    // The block's shortcuts are heard before the editor's own keymap.
    let on_key: KeyFilter =
        Box::new(move |event, modifiers, _| shortcut(kb, &event.key_without_modifiers, modifiers));
    let on_event = move |event: EditorEvent| {
        if matches!(event, EditorEvent::Edited { .. }) {
            kb.edited();
        }
    };
    // The links are painted again whenever any note changes, since a new note can resolve a
    // link, and once the editor is ready.
    let links = RenderEffect::new(move |_| {
        let text = kb.text(id);
        if let Some(editor) = kb.editor.get() {
            paint_links(kb, &editor, &text);
        }
    });
    on_cleanup_local(move || {
        drop(links);
        kb.editor.set(None);
    });
    let config = EditorConfig {
        gutter: GutterMode::None,
        ..EditorConfig::default()
    };

    AnyView::new(view! {
        box(
            class = "kb-editor-frame",
            // Ctrl and a press on a wiki link opens its note, before the editor moves its caret.
            on:pointer_down:capture = move |ev| {
                if ev.button != Some(PointerButton::Primary) || !ev.modifiers.primary() {
                    return;
                }
                let Some(editor) = kb.editor.get_untracked() else { return };
                let Some(byte) = editor.byte_for_point(ev.position.x.0, ev.position.y.0) else { return };
                let text = kb.doc(id).map(|doc| doc.text()).unwrap_or_default();
                if let Some(link) = scan::wiki_refs(&text).into_iter().find(|l| l.range.contains(&byte)) {
                    ev.prevent_default();
                    ev.stop_propagation();
                    kb.follow(&link.target, false);
                }
            }
        ) {
            Editor(
                class = "kb-editor",
                document = doc,
                language = "markdown",
                registry = languages(),
                config = config,
                autofocus = false,
                on_key = on_key,
                on_event = Box::new(on_event) as Box<dyn Fn(_)>,
                // Called while the editor is being built, so it reads nothing it would track.
                on_ready = Box::new(move |editor: EditorHandle| {
                    if let Some(line) = kb.reveal.get_untracked() {
                        kb.reveal.set(None);
                        reveal(&editor, line);
                    }
                    kb.editor.set(Some(editor));
                }) as Box<dyn Fn(_)>
            )
        }
    })
}
