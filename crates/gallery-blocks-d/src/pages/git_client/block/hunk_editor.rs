use std::ops::Range;
use std::rc::Rc;

use gallery_kit::code::languages;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_editor::{
    Decoration, Document, EditOptions, EditorConfig, EditorHandle, EditorProps, GutterMark,
    GutterMode, GutterSource,
};

/// A diff document and what every editor over it draws: the bands, the marks and the numbers.
#[derive(Clone)]
pub struct PaneView {
    pub document: Document,
    pub decorations: Rc<Vec<Decoration>>,
    pub marks: Rc<Vec<GutterMark>>,
    pub gutter: GutterSource,
    /// How many character cells the gutter's numbers need.
    pub cells: u16,
}

/// A read-only editor over one hunk's lines of a diff document.
///
/// `line_window` makes the editor draw exactly those lines and size itself to them, so a hunk
/// sits in the page's own scroll region at its natural height. Every hunk of a file is a window
/// onto one shared `Document`, so the text is highlighted as one file. The line numbers come
/// from a custom gutter source, because a diff's numbers are the file's, not the document's;
/// the bands are `LineBackground` decorations and the `+` and `−` are gutter marks, all named
/// by custom properties the style sheet sets.
#[component]
pub fn HunkEditor(
    pane: PaneView,
    window: Range<usize>,
    language: Option<&'static str>,
) -> impl IntoView {
    let config = EditorConfig {
        gutter: GutterMode::Custom { cells: pane.cells },
        blink: false,
        smooth_scroll: false,
        line_window: Some(window),
        edit: EditOptions {
            read_only: true,
            ..EditOptions::default()
        },
        ..EditorConfig::default()
    };
    let ready = {
        let pane = pane.clone();
        move |editor: EditorHandle| {
            editor.set_gutter_source(Some(pane.gutter.clone()));
            editor.set_decorations("diff", pane.decorations.as_ref().clone());
            editor.set_gutter_marks("diff", pane.marks.as_ref().clone());
        }
    };

    view! {
        Editor(
            class = "gitc-code",
            document = pane.document.clone(),
            config = config,
            language = language.unwrap_or("text"),
            registry = languages(),
            autofocus = false,
            on_ready = Box::new(ready) as Box<dyn Fn(EditorHandle)>
        )
    }
}
