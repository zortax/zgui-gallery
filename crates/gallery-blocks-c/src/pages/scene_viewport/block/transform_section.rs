use zgui::prelude::*;
use zgui::{component, view};

use super::editor::Editor;
use super::format::Format;
use super::object_panel::{get, set};
use super::scrub_field::ScrubFieldProps;
use super::section::{PropProps, SectionProps};

/// The selected object's location, rotation and scale. X, Y and Z of each are one block of
/// fields, as Blender stacks them; each scrubs by its letter and makes one step of undo.
#[component]
pub fn TransformSection(editor: Editor) -> impl IntoView {
    view! {
        Section(title = "Transform") {
            Prop(label = "Location") {
                column(class = "sv-group") {
                    ScrubField(
                        editor = editor,
                        letter = "X",
                        name = "Location X",
                        format = Format::METRES,
                        undo = "Move {}",
                        read = |e| get(e, |o| o.location[0]),
                        write = |e, v| set(e, |o| o.location[0] = v)
                    )
                    ScrubField(
                        editor = editor,
                        letter = "Y",
                        name = "Location Y",
                        format = Format::HEIGHT,
                        undo = "Move {}",
                        read = |e| get(e, |o| o.location[1]),
                        write = |e, v| set(e, |o| o.location[1] = v)
                    )
                    ScrubField(
                        editor = editor,
                        letter = "Z",
                        name = "Location Z",
                        format = Format::METRES,
                        undo = "Move {}",
                        read = |e| get(e, |o| o.location[2]),
                        write = |e, v| set(e, |o| o.location[2] = v)
                    )
                }
            }
            Prop(label = "Rotation") {
                column(class = "sv-group") {
                    ScrubField(
                        editor = editor,
                        letter = "X",
                        name = "Rotation X",
                        format = Format::DEGREES,
                        undo = "Rotate {}",
                        per_px = 1.0,
                        read = |e| get(e, |o| o.rotation[0]),
                        write = |e, v| set(e, |o| o.rotation[0] = v)
                    )
                    ScrubField(
                        editor = editor,
                        letter = "Y",
                        name = "Rotation Y",
                        format = Format::DEGREES,
                        undo = "Rotate {}",
                        per_px = 1.0,
                        read = |e| get(e, |o| o.rotation[1]),
                        write = |e, v| set(e, |o| o.rotation[1] = v)
                    )
                    ScrubField(
                        editor = editor,
                        letter = "Z",
                        name = "Rotation Z",
                        format = Format::DEGREES,
                        undo = "Rotate {}",
                        per_px = 1.0,
                        read = |e| get(e, |o| o.rotation[2]),
                        write = |e, v| set(e, |o| o.rotation[2] = v)
                    )
                }
            }
            Prop(label = "Scale") {
                ScrubField(
                    editor = editor,
                    letter = "S",
                    name = "Scale",
                    format = Format::SCALE,
                    undo = "Scale {}",
                    read = |e| get(e, |o| o.scale),
                    write = |e, v| set(e, |o| o.scale = v)
                )
            }
        }
    }
}
