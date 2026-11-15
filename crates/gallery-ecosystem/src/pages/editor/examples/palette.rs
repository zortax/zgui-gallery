use gallery_kit::code::languages;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_editor::EditorProps;
use zgui_ui::prelude::*;

use crate::samples::MAIN_RS;

const CSS: &str = include_str!("palette.css");

#[component]
pub fn EditorPalette() -> impl IntoView {
    install_stylesheet("example-editor-palette", CSS);
    let palette = RwSignal::new_local(vec!["theme".to_owned()]);
    // The palette is a data attribute; the sheet maps it to `--syntax-*` properties, which the
    // editor inherits.
    let selected = move || palette.get().first().cloned();
    // Pressing the chosen item would empty a single-choice group; keep one chosen.
    let choice = Binding::controlled(palette, move |picked: Vec<String>| {
        if !picked.is_empty() {
            palette.set(picked);
        }
    });

    view! {
        column(class = "editor-palette") {
            row(class = "editor-palette__bar") {
                ToggleGroup(value = choice, size = ToggleSize::Sm, label = "Palette") {
                    ToggleGroupItem(value = "theme") {"Theme"}
                    ToggleGroupItem(value = "mono") {"Monochrome"}
                    ToggleGroupItem(value = "warm") {"Warm"}
                    ToggleGroupItem(value = "cool") {"Cool"}
                }
            }
            Editor(
                class = "editor-palette__editor",
                attr:data-palette = selected,
                text = MAIN_RS,
                language = "rust",
                registry = languages(),
                autofocus = false
            )
        }
    }
}
