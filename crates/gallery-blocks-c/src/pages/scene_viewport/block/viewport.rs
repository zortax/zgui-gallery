use zgui::prelude::*;
use zgui::{component, view};

use super::editor::Editor;
use super::stage::StageProps;
use super::viewport_header::ViewportHeaderProps;

/// The 3D view: its header of shading toggles over the stage the shader paints.
#[component]
pub fn Viewport(editor: Editor, stage: NodeRef) -> impl IntoView {
    view! {
        column(class = "sv-viewport") {
            ViewportHeader(editor = editor)
            Stage(editor = editor, node = stage)
        }
    }
}
