use gallery_kit::code::languages;
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_editor::{CursorStyle, EditorHandle, EditorProps, GutterMode};
use zgui_ui::prelude::*;

use crate::samples::{LANGUAGES, sample};

const CSS: &str = include_str!("playground.css");

/// The gutter modes the toggle group offers, by value.
fn gutter_mode(value: &str) -> GutterMode {
    match value {
        "relative" => GutterMode::Relative,
        "none" => GutterMode::None,
        _ => GutterMode::Absolute,
    }
}

/// The caret shapes the select offers, by value.
fn cursor_style(value: &str) -> CursorStyle {
    match value {
        "block" => CursorStyle::Block,
        "underline" => CursorStyle::Underline,
        "hollow" => CursorStyle::Hollow,
        _ => CursorStyle::Bar,
    }
}

#[component]
pub fn EditorPlayground() -> impl IntoView {
    install_stylesheet("example-editor-playground", CSS);
    // The handle arrives through `on_ready` once the editor is built.
    let handle = RwSignal::new_local(None::<EditorHandle>);
    let language = RwSignal::new_local("rust".to_owned());
    let gutter = RwSignal::new_local(vec!["absolute".to_owned()]);
    let cursor = RwSignal::new_local("bar".to_owned());
    let read_only = RwSignal::new_local(false);
    let smooth = RwSignal::new_local(true);

    // Each control drives the mounted editor through its handle.
    let with = move |apply: &dyn Fn(&EditorHandle)| {
        if let Some(editor) = handle.get_untracked() {
            apply(&editor);
        }
    };
    let on_language = UnsyncCallback::new(move |name: String| {
        with(&|editor| {
            editor.set_text(sample(&name).text);
            editor.set_language(Some(&name));
        });
    });
    // A single-choice group can be emptied by pressing the chosen item; keep one chosen.
    let gutter_choice = Binding::controlled(gutter, move |values: Vec<String>| {
        if let Some(value) = values.first() {
            with(&|editor| editor.set_gutter(gutter_mode(value)));
            gutter.set(values);
        }
    });
    let on_cursor = UnsyncCallback::new(move |value: String| {
        with(&|editor| editor.set_cursor_style(cursor_style(&value)));
    });
    let on_read_only = UnsyncCallback::new(move |locked: bool| {
        with(&|editor| {
            let mut options = editor.edit_options();
            options.read_only = locked;
            editor.set_edit_options(options);
        });
    });
    let on_smooth = UnsyncCallback::new(move |glide: bool| {
        with(&|editor| editor.set_smooth_scroll(glide));
    });

    // The status bar reads the handle's signals.
    let position = move || {
        handle
            .get()
            .map(|editor| editor.cursor_position().get())
            .unwrap_or_default()
    };
    let lines = move || {
        handle
            .get()
            .map(|editor| {
                editor.revision().get();
                editor.query(|snapshot| snapshot.line_count())
            })
            .unwrap_or_default()
    };

    view! {
        column(class = "editor-playground") {
            row(class = "editor-playground__toolbar") {
                Select(value = language, on_change = on_language) {
                    SelectTrigger(size = SelectTriggerSize::Sm, label = "Language") {
                        SelectValue()
                    }
                    SelectContent {
                        {LANGUAGES
                            .iter()
                            .map(|lang| view! {
                                SelectItem(value = lang.name) {{lang.label}}
                            }.into_view())
                            .collect::<Vec<_>>()}
                    }
                }
                ToggleGroup(
                    value = gutter_choice,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Line numbers"
                ) {
                    ToggleGroupItem(value = "absolute") {"Absolute"}
                    ToggleGroupItem(value = "relative") {"Relative"}
                    ToggleGroupItem(value = "none") {"None"}
                }
                Select(value = cursor, on_change = on_cursor) {
                    SelectTrigger(size = SelectTriggerSize::Sm, label = "Caret") {
                        SelectValue()
                    }
                    SelectContent {
                        SelectItem(value = "bar") {"Bar caret"}
                        SelectItem(value = "block") {"Block caret"}
                        SelectItem(value = "underline") {"Underline caret"}
                        SelectItem(value = "hollow") {"Hollow caret"}
                    }
                }
                row(class = "editor-playground__switches") {
                    row(class = "editor-playground__switch") {
                        Switch(checked = read_only, on_change = on_read_only, size = SwitchSize::Sm)
                        text {"Read-only"}
                    }
                    row(class = "editor-playground__switch") {
                        Switch(checked = smooth, on_change = on_smooth, size = SwitchSize::Sm)
                        text {"Smooth scroll"}
                    }
                }
            }
            Editor(
                class = "editor-playground__editor",
                text = sample("rust").text,
                language = "rust",
                // The bundled grammars, with CSS registered beside them.
                registry = languages(),
                autofocus = false,
                on_ready = Box::new(move |editor| handle.set(Some(editor))) as Box<dyn Fn(_)>
            )
            row(class = "editor-playground__status") {
                text {{move || {
                    let at = position();
                    format!("Ln {}, Col {}", at.line + 1, at.col + 1)
                }}}
                text {{move || format!("{} lines", lines())}}
                spacer()
                text {{move || if read_only.get() { "Read-only" } else { "Editing" }}}
                text {"Spaces: 4"}
                text(class = "editor-playground__language") {{move || {
                    sample(&language.get()).label
                }}}
            }
        }
    }
}
