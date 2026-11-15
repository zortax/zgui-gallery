use zgui::prelude::*;
use zgui::{component, view};

use super::data;
use super::editor::Editor;

/// The palette as a grid of swatches, the current one ringed. `PopoverContent` rebuilds its
/// children each time it opens, so they are built here rather than captured.
#[component]
pub fn SwatchGrid(
    editor: Editor,
    name: &'static str,
    palette: &'static [(&'static str, u32); 16],
    read: fn(Editor) -> Option<usize>,
    write: fn(Editor, usize),
    undo: &'static str,
) -> impl IntoView {
    let pick = move |index: usize| {
        if read(editor) != Some(index) {
            write(editor, index);
            editor.commit(undo.replace("{}", &editor.selected_name()));
        }
    };
    let cells = palette
        .iter()
        .enumerate()
        .map(|(index, (label, rgb))| {
            let current = move || (read(editor) == Some(index)).then(|| "true".to_owned());
            view! {
                control(
                    class = "sv-swatch",
                    tabindex = Focus::Sequential,
                    attr:data-current = current,
                    style:background-color = {Some(data::hex(*rgb))},
                    a11y:role = {Role::Button},
                    a11y:label = {*label},
                    on:click = move |_| pick(index),
                    on:key_down = move |ev| {
                        if matches!(ev.key, Key::Named(NamedKey::Enter | NamedKey::Space)) {
                            pick(index);
                        }
                    }
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let current = move || {
        read(editor).map_or_else(String::new, |i| {
            format!("{} · {}", palette[i].0, data::hex(palette[i].1))
        })
    };

    view! {
        column(class = "sv-swatches__panel") {
            row(class = "sv-swatches__head") {
                text(class = "sv-swatches__title") {{name}}
                text(class = "sv-swatches__current") {{move || current()}}
            }
            box(class = "sv-swatches__grid") {
                {cells}
            }
        }
    }
}
