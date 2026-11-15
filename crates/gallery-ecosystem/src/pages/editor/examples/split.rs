use gallery_kit::code::languages;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_editor::{Document, EditorConfig, EditorProps, GutterMode};

use crate::samples::EVAL_RS;

const CSS: &str = include_str!("split.css");

#[component]
pub fn EditorSplitView() -> impl IntoView {
    install_stylesheet("example-editor-split", CSS);
    // One buffer, two windows: an edit in either pane is the edit, and either can undo it.
    let document = Document::new(EVAL_RS);
    let relative = EditorConfig {
        gutter: GutterMode::Relative,
        ..EditorConfig::default()
    };

    view! {
        row(class = "editor-split") {
            column(class = "editor-split__pane") {
                text(class = "editor-split__title") {"eval.rs · absolute"}
                Editor(
                    class = "editor-split__editor",
                    document = document.clone(),
                    language = "rust",
                    registry = languages(),
                    autofocus = false
                )
            }
            column(class = "editor-split__pane") {
                text(class = "editor-split__title") {"eval.rs · relative"}
                Editor(
                    class = "editor-split__editor",
                    document = document,
                    config = relative,
                    language = "rust",
                    registry = languages(),
                    autofocus = false
                )
            }
        }
    }
}
