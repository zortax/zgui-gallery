use zgui::prelude::*;
use zgui::{component, view};

use super::editor::{Drag, Editor};
use super::model::Shading;

/// The status line: what a drag in the viewport would do, the mode and the selection.
#[component]
pub fn StatusBar(editor: Editor) -> impl IntoView {
    let flag = |on: bool| on.then(|| "true".to_owned());
    let mode = move |m: Option<Drag>| move || flag(editor.drag.get() == m);
    let shading = move || match editor.shading.get() {
        Shading::Solid => "Solid",
        Shading::Material => "Material preview",
        Shading::Normals => "Normals",
        Shading::Wire => "Wireframe",
    };
    let picked = move || {
        editor.selected().map_or_else(
            || "Nothing selected".to_owned(),
            |o| format!("{} · {}", o.name, o.kind.label()),
        )
    };

    view! {
        row(class = "sv-status") {
            // The three hints share one cell, so the line never changes width as a drag starts.
            stack(class = "sv-status__hints") {
                text(class = "sv-status__hint sv-alt", attr:data-shown = mode(None)) {
                    "Drag to orbit · Shift+drag or middle to pan · Wheel to zoom · Click to select"
                }
                text(class = "sv-status__hint sv-alt", attr:data-shown = mode(Some(Drag::Orbit))) {
                    "Orbiting · release to stop · Shift to pan instead next time"
                }
                text(class = "sv-status__hint sv-alt", attr:data-shown = mode(Some(Drag::Pan))) {
                    "Panning · release to stop"
                }
            }
            box(class = "sv-divider")
            text(class = "sv-status__shading") {{move || shading()}}
            box(class = "sv-divider")
            text(class = "sv-status__picked") {{move || picked()}}
            box(class = "sv-divider")
            text(class = "sv-status__version") {"zgui 0.1 · WGSL"}
        }
    }
}
