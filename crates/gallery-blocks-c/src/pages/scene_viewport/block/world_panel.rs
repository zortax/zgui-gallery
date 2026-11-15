use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::SKY;
use super::editor::Editor;
use super::format::Format;
use super::model::World;
use super::section::{PropProps, SectionProps};
use super::slider_field::SliderFieldProps;
use super::swatch_field::SwatchFieldProps;

/// Skies to start from: the two sky colours, the sun's elevation and azimuth, and the ambient.
const PRESETS: [(&str, World); 4] = [
    (
        "Noon",
        World {
            zenith: 0,
            horizon: 2,
            sun_azimuth: 135.0,
            sun_elevation: 42.0,
            ambient: 0.35,
        },
    ),
    (
        "Cloudy",
        World {
            zenith: 4,
            horizon: 3,
            sun_azimuth: 100.0,
            sun_elevation: 64.0,
            ambient: 0.7,
        },
    ),
    (
        "Dusk",
        World {
            zenith: 6,
            horizon: 8,
            sun_azimuth: 250.0,
            sun_elevation: 9.0,
            ambient: 0.3,
        },
    ),
    (
        "Night",
        World {
            zenith: 10,
            horizon: 11,
            sun_azimuth: 300.0,
            sun_elevation: 24.0,
            ambient: 0.15,
        },
    ),
];

fn world(editor: Editor, field: fn(&World) -> f64) -> Option<f64> {
    Some(field(&editor.world.get()))
}

/// The world's settings, shown when nothing is picked or the sun is: the sky's two colours,
/// the sun's angle and the ambient light. It shares one cell with the object and camera panels.
#[component]
pub fn WorldPanel(editor: Editor) -> impl IntoView {
    let presets = PRESETS
        .into_iter()
        .map(|(label, preset)| {
            let current = move || (editor.world.get() == preset).then(|| "true".to_owned());
            view! {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    class = "sv-preset",
                    attr:data-current = current,
                    on:click = move |_| {
                        editor.edit_world(|w| *w = preset);
                        editor.commit(format!("World: {label}"));
                    }
                ) {{label}}
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "sv-panel") {
            Section(title = "Sky") {
                Prop(label = "Preset") {
                    box(class = "sv-presets") { {presets} }
                }
                Prop(label = "Zenith") {
                    SwatchField(
                        editor = editor,
                        name = "Zenith",
                        palette = &SKY,
                        undo = "Sky zenith",
                        read = |e| Some(e.world.get().zenith),
                        write = |e, i| e.edit_world(|w| w.zenith = i)
                    )
                }
                Prop(label = "Horizon") {
                    SwatchField(
                        editor = editor,
                        name = "Horizon",
                        palette = &SKY,
                        undo = "Sky horizon",
                        read = |e| Some(e.world.get().horizon),
                        write = |e, i| e.edit_world(|w| w.horizon = i)
                    )
                }
            }
            Section(title = "Sun") {
                Prop(label = "Elevation") {
                    SliderField(
                        editor = editor,
                        name = "Sun elevation",
                        format = Format::ELEVATION,
                        undo = "Sun elevation",
                        read = |e| world(e, |w| w.sun_elevation),
                        write = |e, v| e.edit_world(|w| w.sun_elevation = v)
                    )
                }
                Prop(label = "Azimuth") {
                    SliderField(
                        editor = editor,
                        name = "Sun azimuth",
                        format = Format::AZIMUTH,
                        undo = "Sun azimuth",
                        read = |e| world(e, |w| w.sun_azimuth),
                        write = |e, v| e.edit_world(|w| w.sun_azimuth = v)
                    )
                }
            }
            Section(title = "Light") {
                Prop(label = "Ambient") {
                    SliderField(
                        editor = editor,
                        name = "Ambient light",
                        format = Format::UNIT,
                        undo = "Ambient light",
                        read = |e| world(e, |w| w.ambient),
                        write = |e, v| e.edit_world(|w| w.ambient = v)
                    )
                }
            }
        }
    }
}
