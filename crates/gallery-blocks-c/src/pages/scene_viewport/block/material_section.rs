use zgui::prelude::*;
use zgui::{component, view};

use super::data::PALETTE;
use super::editor::Editor;
use super::format::Format;
use super::object_panel::{get, set};
use super::section::{PropProps, SectionProps};
use super::slider_field::SliderFieldProps;
use super::swatch_field::SwatchFieldProps;

/// The selected object's material: a base colour from the palette, and how rough and how
/// metallic it is.
#[component]
pub fn MaterialSection(editor: Editor) -> impl IntoView {
    view! {
        Section(title = "Material") {
            Prop(label = "Base colour") {
                SwatchField(
                    editor = editor,
                    name = "Base colour",
                    palette = &PALETTE,
                    undo = "Recolour {}",
                    read = |e| e.selected().map(|o| o.colour),
                    write = |e, i| set(e, |o| o.colour = i)
                )
            }
            Prop(label = "Roughness") {
                SliderField(
                    editor = editor,
                    name = "Roughness",
                    format = Format::UNIT,
                    undo = "Roughness of {}",
                    read = |e| get(e, |o| o.roughness),
                    write = |e, v| set(e, |o| o.roughness = v)
                )
            }
            Prop(label = "Metallic") {
                SliderField(
                    editor = editor,
                    name = "Metallic",
                    format = Format::UNIT,
                    undo = "Metallic of {}",
                    read = |e| get(e, |o| o.metallic),
                    write = |e, v| set(e, |o| o.metallic = v)
                )
            }
        }
    }
}
