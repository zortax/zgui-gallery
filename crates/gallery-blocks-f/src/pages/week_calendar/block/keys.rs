use zgui::prelude::*;

use super::planner::Planner;
use super::time::{SNAP, monday_of};

/// The grid's keys. The grid keeps the focus; the keys walk the selection inside it.
///
/// The up and down arrows select the event before or after the selected one, and the left and
/// right arrows the nearest event on the day before or after; Home and End select the first and
/// the last. With Alt held the arrows move the selected event instead, a quarter of an hour or a
/// day, and Alt+Shift+Up or Down makes it a quarter of an hour shorter or longer. Enter opens
/// its editor, Delete removes it and Escape lets it go. Ctrl+Z undoes and Ctrl+Shift+Z or Ctrl+Y
/// redoes.
pub fn on_key(planner: Planner, ev: &mut EventCx<'_, events::KeyDown>) {
    // Keys pressed on a day's name, inside the grid's head, are that button's.
    if planner.is_pressed() || ev.target != ev.current {
        return;
    }
    let selected = planner.selected.get_untracked();
    let step = i32::from(SNAP);
    let (alt, shift) = (ev.modifiers.alt(), ev.modifiers.shift());
    match &ev.key {
        Key::Character(text) if ev.modifiers.primary() => {
            match text.to_ascii_lowercase().as_str() {
                "z" if shift => planner.redo(),
                "z" => planner.undo(),
                "y" => planner.redo(),
                _ => return,
            }
        }
        Key::Named(key) if alt => match (key, selected) {
            (NamedKey::ArrowUp, Some(id)) if shift => planner.stretch(id, -step),
            (NamedKey::ArrowDown, Some(id)) if shift => planner.stretch(id, step),
            (NamedKey::ArrowUp, Some(_)) => planner.nudge(-step, 0),
            (NamedKey::ArrowDown, Some(_)) => planner.nudge(step, 0),
            (NamedKey::ArrowLeft, Some(_)) => planner.nudge(0, -1),
            (NamedKey::ArrowRight, Some(_)) => planner.nudge(0, 1),
            // With nothing to move, Alt+Left and Right are the window's back and forward.
            _ => return,
        },
        Key::Named(key) => match (key, selected) {
            (NamedKey::ArrowUp, _) => planner.select_step(false),
            (NamedKey::ArrowDown, _) => planner.select_step(true),
            (NamedKey::ArrowLeft, _) => planner.select_across(-1),
            (NamedKey::ArrowRight, _) => planner.select_across(1),
            (NamedKey::Home, _) => planner.select_end(true),
            (NamedKey::End, _) => planner.select_end(false),
            (NamedKey::Enter, Some(id)) => planner.open_editor(id),
            (NamedKey::Delete | NamedKey::Backspace, Some(id)) => planner.delete(id),
            (NamedKey::Escape, Some(_)) => planner.selected.set(None),
            _ => return,
        },
        _ => return,
    }
    // A key the grid used is not also an enclosing view's: the arrows do not scroll it too.
    ev.prevent_default();
    ev.stop_propagation();
}

/// The month's keys: the arrows move the focused day by a day or a week, Page Up and Page Down
/// by a month, Home and End to the start and end of its week, and Enter opens it in the Day view.
pub fn on_month_key(planner: Planner, ev: &mut EventCx<'_, events::KeyDown>) {
    let focus = planner.focus.get_untracked();
    let monday = monday_of(focus);
    let to = match &ev.key {
        Key::Named(NamedKey::ArrowLeft) => focus.add_days(-1),
        Key::Named(NamedKey::ArrowRight) => focus.add_days(1),
        Key::Named(NamedKey::ArrowUp) => focus.add_days(-7),
        Key::Named(NamedKey::ArrowDown) => focus.add_days(7),
        Key::Named(NamedKey::PageUp) => focus.add_months(-1),
        Key::Named(NamedKey::PageDown) => focus.add_months(1),
        Key::Named(NamedKey::Home) => monday,
        Key::Named(NamedKey::End) => monday.add_days(6),
        Key::Named(NamedKey::Enter) => {
            // The month goes out of view, so the focus goes on to the day's grid.
            planner.open_day(focus);
            planner.port.focus();
            ev.prevent_default();
            ev.stop_propagation();
            return;
        }
        _ => return,
    };
    planner.focus.set(to);
    ev.prevent_default();
    ev.stop_propagation();
}
