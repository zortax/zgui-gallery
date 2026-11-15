use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{SCENE_H, SCENE_W};
use super::stage::StageProps;
use super::workspace::Workspace;

/// The scene document: its tools above, and the stage on a dotted backdrop, where a press
/// selects a node.
#[component]
pub fn SceneView(ws: Workspace) -> impl IntoView {
    let tool = RwSignal::new_local(vec!["select".to_owned()]);
    let tools = [
        ("select", lucide::MOUSE_POINTER_2, "Select"),
        ("move", lucide::MOVE, "Move"),
        ("rotate", lucide::ROTATE_CW, "Rotate"),
        ("scale", lucide::SCALING, "Scale"),
    ]
    .into_iter()
    .map(|(value, icon, label)| {
        view! {
            ToggleGroupItem(value = value, label = label) { Lucide(icon = icon) }
        }
        .into_view()
    })
    .collect::<Vec<_>>();

    view! {
        column(class = "dockw-pane dockw-scene") {
            row(class = "dockw-bar") {
                ToggleGroup(value = tool, selection = ToggleSelection::Single, size = ToggleSize::Sm, label = "Tool", class = "dockw-scene__tools") {
                    {tools}
                }
                spacer()
                text(class = "dockw-scene__size") {{format!("{SCENE_W:.0} × {SCENE_H:.0}")}}
            }
            Stage(ws = ws, editing = true)
        }
    }
}
