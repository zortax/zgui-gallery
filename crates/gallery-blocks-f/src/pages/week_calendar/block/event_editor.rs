use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::OverlayState;
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::editor_form::EditorFormProps;
use super::planner::Planner;

/// The editor for the open event, in a popover beside it.
///
/// A popover is usually opened by its own trigger. This one is opened by the grid, so it is
/// built from the parts a `Popover` is made of: an `OverlayState` that the planner's `editing`
/// drives, anchored to the box the grid lays over the selected event, and the `PopoverContent`
/// that finds it.
#[component]
pub fn EventEditor(planner: Planner) -> impl IntoView {
    let open = Binding::controlled(
        Signal::derive_local(move || planner.editing.get().is_some()),
        move |open: bool| {
            if !open {
                planner.close_editor();
            }
        },
    );
    OverlayState::new(open, false, None)
        .anchored_to(planner.anchor)
        .provide();
    // Pressing another event closes the editor and opens it again before it has faded out, so
    // the surface is not built afresh: the form is keyed by the event instead. While it fades
    // out it keeps the event it was showing.
    let last = StoredValue::new_local(None::<u32>);
    let shown = move || {
        let id = planner.editing.get().or_else(|| last.get_value());
        last.set_value(id);
        id.into_iter().collect::<Vec<_>>()
    };
    view! {
        PopoverContent(
            placement = Placement::new(Side::Right, Align::Start),
            offset = 8.0,
            class = "wcal-editor"
        ) {
            for id in move || shown(), key = |id: &u32| *id {
                EditorForm(planner = planner, id = id)
            }
        }
    }
}
