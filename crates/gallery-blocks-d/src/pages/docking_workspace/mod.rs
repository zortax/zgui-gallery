//! The Docking Workspace block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::docking_workspace::DockingWorkspaceProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/docking_workspace.rs",
    "block/workspace.rs",
    "block/dock.rs",
    "block/layout.rs",
    "block/tree.rs",
    "block/tree_ops.rs",
    "block/home.rs",
    "block/presets.rs",
    "block/geometry.rs",
    "block/targets.rs",
    "block/actions.rs",
    "block/arranging.rs",
    "block/drag.rs",
    "block/pop_out.rs",
    "block/keys.rs",
    "block/json.rs",
    "block/panel.rs",
    "block/toolbar.rs",
    "block/layout_menu.rs",
    "block/window_menu.rs",
    "block/dock_field.rs",
    "block/stack_frame.rs",
    "block/tab_strip.rs",
    "block/dock_tab.rs",
    "block/stack_actions.rs",
    "block/stack_menu.rs",
    "block/float_grip.rs",
    "block/splitter.rs",
    "block/panel_body.rs",
    "block/drop_overlay.rs",
    "block/drag_ghost.rs",
    "block/empty_dock.rs",
    "block/status_bar.rs",
    "block/panel_content.rs",
    "block/panel_bar.rs",
    "block/studio.rs",
    "block/data.rs",
    "block/tree_list.rs",
    "block/explorer.rs",
    "block/outline.rs",
    "block/properties.rs",
    "block/scrub_field.rs",
    "block/console.rs",
    "block/problems.rs",
    "block/scene_view.rs",
    "block/preview.rs",
    "block/stage.rs",
    "block/selection_box.rs",
    "block/scene_paint.rs",
    "block/script_view.rs",
    "block/timeline.rs",
    "block/inspector.rs",
    "block/layout_view.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Docking Workspace",
            lead = "A docking workspace with tabbed panels you can split, float, maximise or pop \
                    out into a window, plus four layout presets.",
            trail = vec!["Blocks", "Developer"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                DockingWorkspace()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "menu") {"Menu"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "slider") {"Slider"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "badge") {"Badge"}
                    PageLink(to = "kbd") {"Kbd"}
                    PageLink(to = "separator") {"Separator"}
                    PageLink(to = "resizable") {"Resizable"}
                    PageLink(to = "motion") {"Motion"}
                    PageLink(to = "ecosystem/editor") {"zgui-editor"}
                }
                Prose(text = "The splits are custom: every stack is absolutely placed from one \
                    layout tree, so presets and drops animate and panels move without being \
                    rebuilt. Popped-out panels open with \
                    `use_windows().open` and share the dock's signals.")
            }
        }
    }
}
