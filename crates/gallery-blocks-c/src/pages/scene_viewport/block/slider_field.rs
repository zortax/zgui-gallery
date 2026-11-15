use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::editor::Editor;
use super::format::Format;

/// A slider with its value in a fixed slot beside it. A drag changes the scene as it goes and
/// becomes one step of undo when the pointer comes up; the arrow keys make a step each.
#[component]
pub fn SliderField(
    editor: Editor,
    /// What a reader hears it called.
    name: &'static str,
    read: fn(Editor) -> Option<f64>,
    write: fn(Editor, f64),
    /// The undo step's name, `{}` standing for the selected object's.
    undo: &'static str,
    format: Format,
) -> impl IntoView {
    let value = Binding::controlled(
        Signal::derive_local(move || read(editor).unwrap_or(format.min)),
        move |v: f64| write(editor, format.keep(v)),
    );
    let off = Signal::derive_local(move || read(editor).is_none());
    let commit = move || editor.commit(undo.replace("{}", &editor.selected_name()));

    view! {
        row(
            class = "sv-slider",
            on:pointer_up = move |_| commit(),
            on:key_up = move |_| commit()
        ) {
            Slider(
                value = value,
                min = format.min,
                max = format.max,
                step = format.step,
                disabled = off,
                label = name,
                class = "sv-slider__track"
            )
            text(class = "sv-slider__value") {{move || format.show(read(editor))}}
        }
    }
}
