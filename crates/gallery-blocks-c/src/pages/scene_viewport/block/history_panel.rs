use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::editor::Editor;
use super::history_row::{HistoryRowProps, STEP_ROW};

/// The undo history, oldest first, as Blender's Undo History lists it. The step the scene is at
/// is filled in, the steps after it can be redone and are dimmed, and a click on any step goes
/// there. The list keeps its scrollbar gutter, so its rows keep their width as it grows.
#[component]
pub fn HistoryPanel(editor: Editor) -> impl IntoView {
    let len = Memo::new(move |_| editor.history.with(Vec::len));
    let steps = move || (0..len.get()).collect::<Vec<usize>>();
    let scroll = NodeRef::new();
    // The current step is kept in sight as steps are added and undone.
    let follow = RenderEffect::new(move |_| {
        let at = editor.at.get();
        let _ = len.get();
        bring_into_view(scroll, at);
    });
    on_cleanup_local(move || drop(follow));
    let summary = move || {
        let (at, len) = (editor.at.get(), len.get());
        format!("Step {:02} of {:02}", at + 1, len)
    };

    view! {
        column(class = "sv-history") {
            row(class = "sv-pane-head") {
                text(class = "sv-pane-head__title") {"History"}
                text(class = "sv-pane-head__meta") {{move || summary()}}
            }
            box(node_ref = scroll, class = "sv-history__scroll") {
                box(
                    class = "sv-history__rows",
                    a11y:role = {Role::List},
                    a11y:label = "Undo history",
                    style:height = move || Some(format!("{}px", len.get() as f64 * STEP_ROW))
                ) {
                    for index in move || steps(), key = |i: &usize| *i {
                        HistoryRow(editor = editor, index = index)
                    }
                }
            }
        }
    }
}

/// Scrolls the list so row `index` shows, if it is out of sight.
fn bring_into_view(scroll: NodeRef, index: usize) {
    let at = scroll.scroll_position();
    let scale = scroll.scale();
    let row = STEP_ROW as f32 * scale;
    let top = index as f32 * row;
    let (seen, room) = (at.offset.y.0, at.scrollport.height.0);
    if room <= 0.0 || (top >= seen && top + row <= seen + room) {
        return;
    }
    let to = Point::new(DevicePx(0.0), DevicePx((top + row - room).max(0.0)));
    scroll.scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Smooth);
}
