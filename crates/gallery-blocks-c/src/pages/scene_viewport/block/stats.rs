use zgui::prelude::*;
use zgui::{component, view};

use super::data::SLOTS;
use super::editor::Editor;

/// The stats in the viewport's corner, as Blender prints them: what is in the scene, how fast the
/// view is redrawing, and where the camera is. It floats over the render, and every figure has a
/// fixed format in tabular digits, so an orbit changes digits and never the box.
#[component]
pub fn Stats(editor: Editor) -> impl IntoView {
    let flag = |on: bool| on.then(|| "true".to_owned());
    let count = move || {
        let shown = editor
            .objects
            .with(|all| all.iter().filter(|o| o.visible).count());
        let total = editor.objects.with(Vec::len);
        format!("{total} of {SLOTS} · {shown} shown")
    };
    let selected = move || editor.selected().map_or_else(|| "—".to_owned(), |o| o.name);
    let drawing = move |on: bool| move || flag(editor.fps.get().is_some() == on);
    let fps = move || {
        editor
            .fps
            .get()
            .map_or_else(String::new, |r| format!("{r:5.1} fps"))
    };
    let orbit = move || {
        let c = editor.camera.get();
        format!("{:+06.1}° {:+05.1}° {:05.2}m", c.yaw, c.pitch, c.distance)
    };
    let target = move || {
        let [x, y, z] = editor.camera.get().target;
        format!("{x:+06.2} {y:+06.2} {z:+06.2}")
    };

    view! {
        column(class = "sv-stats", a11y:label = "Scene statistics") {
            row(class = "sv-stats__line") {
                text(class = "sv-stats__label") {"Objects"}
                text(class = "sv-stats__value") {{move || count()}}
            }
            row(class = "sv-stats__line") {
                text(class = "sv-stats__label") {"Selected"}
                text(class = "sv-stats__value sv-stats__name") {{move || selected()}}
            }
            row(class = "sv-stats__line") {
                text(class = "sv-stats__label") {"Redraw"}
                // The rate and "Idle" share one cell, so the line keeps its width.
                stack {
                    text(class = "sv-stats__value sv-stats__fixed sv-alt", attr:data-shown = drawing(true)) {
                        {move || fps()}
                    }
                    text(
                        class = "sv-stats__value sv-stats__idle sv-alt",
                        attr:data-shown = drawing(false)
                    ) {
                        "Idle"
                    }
                }
            }
            row(class = "sv-stats__line") {
                text(class = "sv-stats__label") {"Orbit"}
                text(class = "sv-stats__value sv-stats__fixed") {{move || orbit()}}
            }
            row(class = "sv-stats__line") {
                text(class = "sv-stats__label") {"Target"}
                text(class = "sv-stats__value sv-stats__fixed") {{move || target()}}
            }
        }
    }
}
