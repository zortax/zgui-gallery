use gallery_kit::code::languages;
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_editor::{EditOptions, EditorConfig, EditorHandle, EditorProps, GutterMode};

use super::viewer::Viewer;

/// The body exactly as it came over the wire, in a read-only editor with the JSON grammar.
#[component]
pub fn RawView(viewer: Viewer) -> impl IntoView {
    let editor = StoredValue::new_local(None::<EditorHandle>);
    let body = move || {
        viewer
            .response
            .with(|r| r.as_ref().map(|r| r.body.clone()).unwrap_or_default())
    };
    let paint = RenderEffect::new(move |_| {
        let text = body();
        if let Some(editor) = editor.get_value() {
            editor.set_text(&text);
        }
    });
    on_cleanup_local(move || drop(paint));
    let on_ready = move |handle: EditorHandle| {
        handle.set_text(&body());
        editor.set_value(Some(handle));
    };

    view! {
        box(class = "apic-rbody__host") {
            Editor(
                class = "apic-code apic-raw",
                config = read_only(),
                language = "json",
                registry = languages(),
                autofocus = false,
                on_ready = Box::new(on_ready) as Box<dyn Fn(EditorHandle)>,
                a11y:label = "Raw response body"
            )
        }
    }
}

/// A read-only editor: line numbers, and a caret that does not blink.
pub fn read_only() -> EditorConfig {
    EditorConfig {
        gutter: GutterMode::Absolute,
        blink: false,
        edit: EditOptions {
            read_only: true,
            ..EditOptions::default()
        },
        ..EditorConfig::default()
    }
}
