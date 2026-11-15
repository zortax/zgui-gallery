use zgui::prelude::*;
use zgui::{component, view};

use super::clip_panel::ClipPanelProps;
use super::editor::Editor;
use super::pointer::flag;
use super::project_panel::ProjectPanelProps;

/// The right-hand pane. The clip's settings and the project's share one cell and cross-fade,
/// so selecting and deselecting never changes the pane's size.
#[component]
pub fn Inspector(editor: Editor) -> impl IntoView {
    let selected = move || editor.selected.get().is_some();
    view! {
        column(class = "vt-inspector") {
            row(class = "vt-pane-head") {
                text(class = "vt-pane-head__title") {"Inspector"}
            }
            box(class = "vt-inspector__panes") {
                box(class = "vt-inspector__pane", attr:data-shown = move || flag(selected())) {
                    ClipPanel(editor = editor)
                }
                box(class = "vt-inspector__pane", attr:data-shown = move || flag(!selected())) {
                    ProjectPanel(editor = editor)
                }
            }
        }
    }
}
