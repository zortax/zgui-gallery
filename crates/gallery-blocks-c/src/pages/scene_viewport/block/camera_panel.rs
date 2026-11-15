use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::camera::Camera;
use super::data;
use super::editor::Editor;
use super::format::Format;
use super::model::Pick;
use super::scrub_field::ScrubFieldProps;
use super::section::{PropProps, SectionProps};

/// Reads one number of the camera while its panel is the one shown, so an orbit does not
/// rewrite the fields of a panel nobody sees.
fn camera(editor: Editor, field: fn(&Camera) -> f64) -> Option<f64> {
    (editor.pick.get() == Pick::Camera).then(|| field(&editor.camera.get()))
}

/// Moves the camera at once; the camera is a view, so no field here makes a step of undo.
fn aim(editor: Editor, change: impl FnOnce(&mut Camera)) {
    let mut c = editor.camera.get_untracked();
    change(&mut c);
    editor.set_camera(c);
}

/// The viewport camera: its projection, its orbit and the point it orbits. Scrubbing these
/// moves the view as a drag in it does.
#[component]
pub fn CameraPanel(editor: Editor) -> impl IntoView {
    let projection = Binding::controlled(
        Signal::derive_local(move || {
            vec![
                if editor.camera.get().ortho {
                    "ortho"
                } else {
                    "persp"
                }
                .to_owned(),
            ]
        }),
        move |value: Vec<String>| {
            if let Some(key) = value.first() {
                aim(editor, |c| c.ortho = key == "ortho");
            }
        },
    );

    view! {
        column(class = "sv-panel") {
            Section(title = "Lens") {
                Prop(label = "Projection") {
                    ToggleGroup(
                        value = projection,
                        size = ToggleSize::Sm,
                        label = "Projection",
                        class = "sv-projection"
                    ) {
                        ToggleGroupItem(value = "persp", label = "Perspective") {"Persp"}
                        ToggleGroupItem(value = "ortho", label = "Orthographic") {"Ortho"}
                    }
                }
                Prop(label = "Field of view") {
                    text(class = "sv-readout") {"40.0° vertical · 35 mm"}
                }
            }
            Section(title = "Orbit") {
                Prop(label = "Yaw") {
                    ScrubField(
                        editor = editor,
                        letter = "↻",
                        name = "Yaw",
                        format = Format::YAW,
                        per_px = 0.4,
                        read = |e| camera(e, |c| c.yaw),
                        write = |e, v| aim(e, |c| c.yaw = v)
                    )
                }
                Prop(label = "Pitch") {
                    ScrubField(
                        editor = editor,
                        letter = "↕",
                        name = "Pitch",
                        format = Format::PITCH,
                        per_px = 0.4,
                        read = |e| camera(e, |c| c.pitch),
                        write = |e, v| aim(e, |c| c.pitch = v)
                    )
                }
                Prop(label = "Distance") {
                    ScrubField(
                        editor = editor,
                        letter = "D",
                        name = "Distance",
                        format = Format::DISTANCE,
                        per_px = 0.05,
                        read = |e| camera(e, |c| c.distance),
                        write = |e, v| aim(e, |c| c.distance = v)
                    )
                }
            }
            Section(title = "Target") {
                Prop(label = "Point") {
                    column(class = "sv-group") {
                        ScrubField(
                            editor = editor,
                            letter = "X",
                            name = "Target X",
                            format = Format::METRES,
                            read = |e| camera(e, |c| c.target[0]),
                            write = |e, v| aim(e, |c| c.target[0] = v)
                        )
                        ScrubField(
                            editor = editor,
                            letter = "Y",
                            name = "Target Y",
                            format = Format::HEIGHT,
                            read = |e| camera(e, |c| c.target[1]),
                            write = |e, v| aim(e, |c| c.target[1] = v)
                        )
                        ScrubField(
                            editor = editor,
                            letter = "Z",
                            name = "Target Z",
                            format = Format::METRES,
                            read = |e| camera(e, |c| c.target[2]),
                            write = |e, v| aim(e, |c| c.target[2] = v)
                        )
                    }
                }
                Prop(label = "") {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        class = "sv-reset",
                        on:click = move |_| editor.fly_to(data::CAMERA)
                    ) {"Reset view"}
                }
            }
        }
    }
}
