use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::camera_panel::CameraPanelProps;
use super::editor::Editor;
use super::model::Pick;
use super::object_panel::ObjectPanelProps;
use super::world_panel::WorldPanelProps;

/// Which panel the properties show.
#[derive(Copy, Clone, PartialEq, Eq)]
enum Pane {
    World,
    Camera,
    Object,
}

/// The properties of what is picked. The world, camera and object panels share one grid cell
/// and cross-fade, so the cell is always as tall as the tallest and picking something never
/// moves the panel or anything beside it.
#[component]
pub fn Properties(editor: Editor) -> impl IntoView {
    let pane = Memo::new(move |_| match editor.pick.get() {
        Pick::Nothing | Pick::Sun => Pane::World,
        Pick::Camera => Pane::Camera,
        Pick::Object(_) => Pane::Object,
    });
    let active = move |which: Pane| move || (pane.get() == which).then(|| "true".to_owned());
    let icon = Signal::derive_local(move || match editor.pick.get() {
        Pick::Nothing => lucide::EARTH,
        Pick::Sun => lucide::SUN,
        Pick::Camera => lucide::VIDEO,
        Pick::Object(_) => editor.selected().map_or(lucide::BOX, |o| o.kind.icon()),
    });
    let title = move || match editor.pick.get() {
        Pick::Nothing => "World".to_owned(),
        Pick::Sun => "Sun".to_owned(),
        Pick::Camera => "Viewport camera".to_owned(),
        Pick::Object(_) => editor.selected().map(|o| o.name).unwrap_or_default(),
    };
    let meta = move || match editor.pick.get() {
        Pick::Nothing | Pick::Sun => "Environment".to_owned(),
        Pick::Camera => "View".to_owned(),
        Pick::Object(_) => editor
            .selected()
            .map(|o| o.kind.label().to_owned())
            .unwrap_or_default(),
    };

    view! {
        column(class = "sv-properties") {
            row(class = "sv-properties__head") {
                box(class = "sv-properties__icon") {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
                text(class = "sv-properties__title") {{move || title()}}
                text(class = "sv-properties__meta") {{move || meta()}}
            }
            stack(class = "sv-properties__body") {
                box(class = "sv-properties__pane", attr:data-active = active(Pane::World)) {
                    WorldPanel(editor = editor)
                }
                box(class = "sv-properties__pane", attr:data-active = active(Pane::Camera)) {
                    CameraPanel(editor = editor)
                }
                box(class = "sv-properties__pane", attr:data-active = active(Pane::Object)) {
                    ObjectPanel(editor = editor)
                }
            }
        }
    }
}
