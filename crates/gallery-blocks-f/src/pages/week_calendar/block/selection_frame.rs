use zgui::prelude::*;
use zgui::{component, view};

use super::planner::{HOUR, Planner, across};

/// A box laid exactly over the selected event, which follows it through drags and undo, for the
/// editor popover to be anchored to. It draws nothing, lets presses through to the event under
/// it and is hidden from assistive technology, which hears about the event itself.
#[component]
pub fn SelectionFrame(planner: Planner) -> impl IntoView {
    let selected = move || planner.selected.get().and_then(|id| planner.place(id));
    // When the selection goes, the box stays where it was, so an editor still fading out is not
    // pulled across the grid.
    let last = StoredValue::new_local(None);
    let place = move || {
        let now = selected();
        if now.is_some() {
            last.set_value(now);
        }
        last.get_value()
    };
    let px = |minutes: f32| format!("{}px", minutes / 60.0 * HOUR);
    let x = move || {
        place().map(|(col, lane, width, _, _)| across(col, lane, width, planner.days().len()))
    };
    view! {
        box(
            node_ref = planner.anchor,
            class = "wcal-anchor",
            a11y:hidden = true,
            style:left = move || x().map(|x| x.0),
            style:width = move || x().map(|x| x.1),
            style:top = move || place().map(|p| px(p.3)),
            style:height = move || place().map(|p| px(p.4 - p.3))
        )
    }
}
