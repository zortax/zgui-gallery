//! Changing events, and taking changes back.

use zgui::prelude::*;
use zgui_ui::prelude::Date;

use super::model::{Cal, Event, NEW_TITLE, View};
use super::planner::{HOUR, Planner, days_of};
use super::time::SNAP;

/// How many steps undo remembers.
const DEPTH: usize = 100;

impl Planner {
    /// Remembers the events as they are, to undo back to, and forgets what could be redone.
    fn remember(self, state: Vec<Event>) {
        self.history.update_value(|(past, future)| {
            past.push(state);
            if past.len() > DEPTH {
                past.remove(0);
            }
            future.clear();
        });
    }

    /// Changes the events as one step that undo takes back.
    fn change(self, apply: impl FnOnce(&mut Vec<Event>)) {
        let before = self.events.get_untracked();
        let mut after = before.clone();
        apply(&mut after);
        if after != before {
            self.remember(before);
            self.events.set(after);
        }
    }

    /// Changes one event without a step of its own, as the editor does while it is open.
    pub fn amend(self, id: u32, apply: impl FnOnce(&mut Event)) {
        self.events.update(|events| {
            if let Some(event) = events.iter_mut().find(|e| e.id == id) {
                apply(event);
            }
        });
    }

    /// A new event on `day`, in the first calendar that is shown.
    pub fn create(self, day: Date, start: u16, end: u16) -> u32 {
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        let cal = Cal::ALL
            .into_iter()
            .find(|cal| self.shown.get_untracked()[cal.index()])
            .unwrap_or(Cal::Work);
        self.change(|events| {
            events.push(Event {
                id,
                cal,
                title: NEW_TITLE.to_owned(),
                day,
                start,
                end,
                location: String::new(),
                notes: String::new(),
            });
        });
        self.selected.set(Some(id));
        id
    }

    /// A new hour-long event from the "New event" button: at the next full hour today, or at
    /// nine on another day.
    pub fn create_next(self) {
        let now = self.now.get_untracked();
        let focus = self.focus.get_untracked();
        let start = if focus == now.day {
            ((now.minute as u16 / 60 + 1) * 60).min(23 * 60)
        } else {
            9 * 60
        };
        if self.view.get_untracked() == View::Month {
            self.view.set(View::Week);
        }
        let id = self.create(focus, start, start + 60);
        self.reveal(f32::from(start));
        self.open_editor(id);
    }

    pub fn move_to(self, id: u32, day: Date, start: u16) {
        self.change(|events| {
            if let Some(event) = events.iter_mut().find(|e| e.id == id) {
                let length = event.length();
                event.day = day;
                event.start = start;
                event.end = start + length;
            }
        });
    }

    pub fn resize(self, id: u32, end: u16) {
        self.change(|events| {
            if let Some(event) = events.iter_mut().find(|e| e.id == id) {
                event.end = end.max(event.start + SNAP).min(1440);
            }
        });
    }

    /// Alt+Shift+Up and Down: the end a quarter of an hour earlier or later.
    pub fn stretch(self, id: u32, minutes: i32) {
        let Some(event) = self.event(Some(id)) else {
            return;
        };
        self.resize(id, (i32::from(event.end) + minutes).clamp(0, 1440) as u16);
        self.reveal(f32::from(event.start));
    }

    /// Alt and the arrow keys: a quarter of an hour earlier or later, or a day before or after. An event
    /// moved off the days on screen takes the view with it.
    pub fn nudge(self, minutes: i32, days: i32) {
        let Some(event) = self.event(self.selected.get_untracked()) else {
            return;
        };
        let length = i32::from(event.length());
        let start = (i32::from(event.start) + minutes).clamp(0, 1440 - length) as u16;
        let day = event.day.add_days(days);
        self.move_to(event.id, day, start);
        let shown = days_of(self.view.get_untracked(), self.focus.get_untracked());
        if !shown.contains(&day) {
            self.focus.set(day);
        }
        self.reveal(f32::from(start));
    }

    pub fn delete(self, id: u32) {
        self.close_editor();
        self.change(|events| events.retain(|e| e.id != id));
        if self.selected.get_untracked() == Some(id) {
            self.selected.set(None);
        }
    }

    pub fn undo(self) {
        self.close_editor();
        let mut popped = None;
        self.history.update_value(|(past, _)| popped = past.pop());
        let Some(state) = popped else { return };
        let now = self.events.get_untracked();
        self.history.update_value(|(_, future)| future.push(now));
        self.restore(state);
    }

    pub fn redo(self) {
        self.close_editor();
        let mut popped = None;
        self.history
            .update_value(|(_, future)| popped = future.pop());
        let Some(state) = popped else { return };
        let now = self.events.get_untracked();
        self.history.update_value(|(past, _)| past.push(now));
        self.restore(state);
    }

    fn restore(self, state: Vec<Event>) {
        let selected = self.selected.get_untracked();
        if selected.is_some_and(|id| !state.iter().any(|e| e.id == id)) {
            self.selected.set(None);
        }
        self.events.set(state);
    }

    // ---- the editor ------------------------------------------------------------------------

    pub fn open_editor(self, id: u32) {
        self.selected.set(Some(id));
        if self.editing.get_untracked() != Some(id) {
            self.close_editor();
            self.before_edit
                .set_value(Some(self.events.get_untracked()));
            self.editing.set(Some(id));
        }
    }

    /// Closes the editor. Everything changed while it was open is one step to undo.
    pub fn close_editor(self) {
        if self.editing.get_untracked().is_none() {
            return;
        }
        self.editing.set(None);
        let mut before = None;
        self.before_edit.update_value(|kept| before = kept.take());
        if let Some(before) = before
            && before != self.events.get_untracked()
        {
            self.remember(before);
        }
    }

    // ---- scrolling -------------------------------------------------------------------------

    /// Scrolls the grid as little as it takes to show the minute `minute`, and the hour after.
    pub fn reveal(self, minute: f32) {
        let scale = self.port.scale();
        let position = self.port.scroll_position();
        let offset = position.offset.y.0 / scale;
        let height = position.scrollport.height.0 / scale - super::week_head::HEAD_H;
        let top = minute / 60.0 * HOUR;
        let bottom = top + HOUR;
        if top < offset {
            self.scroll_to(top - HOUR / 2.0);
        } else if bottom > offset + height {
            self.scroll_to(bottom - height + HOUR / 2.0);
        }
    }
}
