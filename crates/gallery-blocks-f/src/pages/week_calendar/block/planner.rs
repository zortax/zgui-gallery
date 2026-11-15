use std::collections::HashMap;
use std::rc::Rc;

use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::view::FrameHandle;
use zgui_ui::prelude::Date;

use super::active_item::ActiveItem;
use super::clock::Now;
use super::data;
use super::layout::{Slot, lay_out};
use super::model::{AllDay, Cal, Event, View};
use super::time::{self, monday_of};

/// One hour of the grid, in CSS pixels. Every vertical position comes from this number, so the
/// style sheet is handed it too (as `--wcal-hour`).
pub const HOUR: f32 = 48.0;

/// What a drag on the grid is doing.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Gesture {
    /// Drawing a new event on empty space.
    Create,
    /// Carrying an event to another time or day.
    Move(u32),
    /// Pulling an event's bottom edge.
    Resize(u32),
}

/// A drag in progress, as the grid draws it: the day column it is over, and its top and bottom
/// in minutes. A new event is drawn snapped; a moved or resized one follows the pointer freely
/// and snaps when it is let go.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Live {
    pub gesture: Gesture,
    pub col: usize,
    pub top: f32,
    pub bottom: f32,
}

impl Live {
    /// Where the event will land if it is let go now.
    pub fn snapped(self) -> (u16, u16) {
        match self.gesture {
            Gesture::Create => (self.top as u16, self.bottom as u16),
            Gesture::Move(_) => {
                let length = (self.bottom - self.top).round() as u16;
                let start = time::snap(self.top).min(1440 - length);
                (start, start + length)
            }
            Gesture::Resize(_) => {
                let start = self.top as u16;
                (start, time::snap(self.bottom).max(start + time::SNAP))
            }
        }
    }
}

/// Earlier states of the events to undo to, and later ones to redo to.
pub type History = (Vec<Vec<Event>>, Vec<Vec<Event>>);

/// The calendar and everything the person is doing to it. Every field is a handle, so `Planner`
/// is `Copy` and travels into every listener. Its methods (here, in `gesture.rs` and in
/// `edit.rs`) are the only code that changes it.
#[derive(Copy, Clone)]
pub struct Planner {
    pub events: RwSignal<Vec<Event>, LocalStorage>,
    pub all_day: StoredValue<Rc<Vec<AllDay>>, LocalStorage>,
    /// Which calendars are shown, by `Cal::index`.
    pub shown: RwSignal<[bool; 4], LocalStorage>,
    pub view: RwSignal<View, LocalStorage>,
    /// The day every view is built around: its week, or its month.
    pub focus: RwSignal<Date, LocalStorage>,
    pub now: RwSignal<Now, LocalStorage>,
    pub selected: RwSignal<Option<u32>, LocalStorage>,
    /// The event whose editor is open.
    pub editing: RwSignal<Option<u32>, LocalStorage>,
    pub live: RwSignal<Option<Live>, LocalStorage>,
    /// Where each event on the shown days sits beside the events it overlaps.
    pub slots: Memo<HashMap<u32, Slot>>,
    /// The scrolling grid, the box of day columns inside it, and the box laid over the selected
    /// event that the editor is anchored to.
    pub port: NodeRef,
    pub canvas: NodeRef,
    pub anchor: NodeRef,
    /// The selected event's element and the focused day's in the month, which the grid and the
    /// month name to a screen reader while they keep the focus.
    pub active_event: ActiveItem,
    pub active_day: ActiveItem,
    pub(super) press: StoredValue<Option<super::gesture::Press>, LocalStorage>,
    pub(super) pointer: StoredValue<(f32, f32), LocalStorage>,
    pub(super) edge_scroll: StoredValue<Option<FrameHandle>, LocalStorage>,
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
    pub(super) history: StoredValue<History, LocalStorage>,
    /// The events as they were when the editor opened, kept to undo the whole edit at once.
    pub(super) before_edit: StoredValue<Option<Vec<Event>>, LocalStorage>,
    pub(super) next_id: StoredValue<u32, LocalStorage>,
}

impl Planner {
    pub fn new(now: Now) -> Self {
        let monday = monday_of(now.day);
        let seeded = data::events(monday);
        let next_id = seeded.iter().map(|e| e.id).max().unwrap_or(0) + 1;
        let events = RwSignal::new_local(seeded);
        let view = RwSignal::new_local(View::Week);
        let focus = RwSignal::new_local(now.day);
        let slots = Memo::new(move |_| {
            let days = days_of(view.get(), focus.get());
            events.with(|events| lay_out(events, &days))
        });
        Self {
            events,
            all_day: StoredValue::new_local(Rc::new(data::all_day(monday))),
            shown: RwSignal::new_local([true; 4]),
            view,
            focus,
            now: RwSignal::new_local(now),
            selected: RwSignal::new_local(None),
            editing: RwSignal::new_local(None),
            live: RwSignal::new_local(None),
            slots,
            port: NodeRef::new(),
            canvas: NodeRef::new(),
            anchor: NodeRef::new(),
            active_event: ActiveItem::new(),
            active_day: ActiveItem::new(),
            press: StoredValue::new_local(None),
            pointer: StoredValue::new_local((0.0, 0.0)),
            edge_scroll: StoredValue::new_local(None),
            // Listeners run outside the window's scope, so the clock is taken while it is current.
            timers: StoredValue::new_local(Timers::current()),
            history: StoredValue::new_local((Vec::new(), Vec::new())),
            before_edit: StoredValue::new_local(None),
            next_id: StoredValue::new_local(next_id),
        }
    }

    /// The days the grid shows as columns: the focused day alone, or its week from Monday.
    pub fn days(self) -> Vec<Date> {
        days_of(self.view.get(), self.focus.get())
    }

    pub fn days_untracked(self) -> Vec<Date> {
        days_of(self.view.get_untracked(), self.focus.get_untracked())
    }

    pub fn is_shown(self, cal: Cal) -> bool {
        self.shown.with(|shown| shown[cal.index()])
    }

    pub fn toggle_calendar(self, cal: Cal) {
        self.shown
            .update(|shown| shown[cal.index()] = !shown[cal.index()]);
        // A hidden event cannot stay selected.
        if !self.shown.with_untracked(|shown| shown[cal.index()])
            && self
                .event(self.selected.get_untracked())
                .is_some_and(|e| e.cal == cal)
        {
            self.close_editor();
            self.selected.set(None);
        }
    }

    pub fn event(self, id: Option<u32>) -> Option<Event> {
        let id = id?;
        self.events
            .with_untracked(|events| events.iter().find(|e| e.id == id).cloned())
    }

    /// One field of an event, tracked.
    pub fn read<T>(self, id: u32, pick: impl Fn(&Event) -> T) -> Option<T> {
        self.events
            .with(|events| events.iter().find(|e| e.id == id).map(pick))
    }

    /// How many events of a calendar fall in the days on screen: the day, the week or the month.
    pub fn count(self, cal: Cal) -> usize {
        let focus = self.focus.get();
        let (first, last) = match self.view.get() {
            View::Month => (focus.first_of_month(), focus.last_of_month()),
            view => {
                let days = days_of(view, focus);
                (days[0], days[days.len() - 1])
            }
        };
        let timed = self.events.with(|events| {
            events
                .iter()
                .filter(|e| e.cal == cal && first <= e.day && e.day <= last)
                .count()
        });
        let whole = self.all_day.with_value(|items| {
            items
                .iter()
                .filter(|item| item.cal == cal && item.from <= last && item.to >= first)
                .count()
        });
        timed + whole
    }

    pub fn today(self) -> Date {
        self.now.get().day
    }

    // ---- navigating ------------------------------------------------------------------------

    pub fn set_view(self, view: View) {
        self.view.set(view);
    }

    /// The previous or next day, week or month.
    pub fn step(self, by: i32) {
        let focus = self.focus.get_untracked();
        self.focus.set(match self.view.get_untracked() {
            View::Day => focus.add_days(by),
            View::Week => focus.add_days(7 * by),
            View::Month => focus.add_months(by),
        });
    }

    pub fn go_today(self) {
        self.focus.set(self.now.get_untracked().day);
    }

    /// Opens one day in the Day view.
    pub fn open_day(self, day: Date) {
        self.focus.set(day);
        self.view.set(View::Day);
    }

    /// What the header calls the time on screen.
    pub fn title(self) -> String {
        let focus = self.focus.get();
        match self.view.get() {
            View::Day => format!("{} {}", time::long_day(focus), focus.year()),
            View::Week => {
                let monday = monday_of(focus);
                time::week_title(monday, monday.add_days(6))
            }
            View::Month => format!("{} {}", time::month_name(focus), focus.year()),
        }
    }

    pub fn subtitle(self) -> String {
        let focus = self.focus.get();
        let week = format!("Week {}", time::iso_week(focus));
        let today = self.today();
        let away = focus.to_days() - today.to_days();
        let when = match (self.view.get(), away) {
            (View::Day, 0) => "Today".to_owned(),
            (View::Day, 1) => "Tomorrow".to_owned(),
            (View::Day, -1) => "Yesterday".to_owned(),
            (View::Month, _) => return format!("{} weeks", weeks_in_month(focus)),
            _ if time::monday_of(focus) == time::monday_of(today) => "This week".to_owned(),
            _ => return week,
        };
        format!("{week} · {when}")
    }

    // ---- geometry --------------------------------------------------------------------------

    /// Where an event is drawn: its column, its left edge and width as fractions of the column,
    /// and its top and bottom in minutes. A dragged event is drawn where the drag has it, the
    /// full width of the column it is over.
    pub fn place(self, id: u32) -> Option<(usize, f32, f32, f32, f32)> {
        if let Some(live) = self.live.get()
            && matches!(live.gesture, Gesture::Move(at) | Gesture::Resize(at) if at == id)
        {
            return Some((live.col, 0.0, 1.0, live.top, live.bottom));
        }
        let slot = self.slots.with(|slots| slots.get(&id).copied())?;
        let (start, end) = self.read(id, |e| (e.start, e.end))?;
        Some((
            slot.col,
            slot.lane,
            slot.span,
            f32::from(start),
            f32::from(end),
        ))
    }
}

/// The days shown as columns for `view` around `focus`.
pub fn days_of(view: View, focus: Date) -> Vec<Date> {
    match view {
        View::Day => vec![focus],
        View::Week | View::Month => {
            let monday = monday_of(focus);
            (0..7).map(|d| monday.add_days(d)).collect()
        }
    }
}

fn weeks_in_month(focus: Date) -> i64 {
    let first = monday_of(focus.first_of_month());
    let last = monday_of(focus.last_of_month());
    (last.to_days() - first.to_days()) / 7 + 1
}

/// `left` and `width` for a box over part of a day column, as percentages of all the columns.
/// The grid's column tracks for `days` columns of equal width.
pub fn tracks(days: usize) -> String {
    format!("repeat({days}, minmax(0, 1fr))")
}

pub fn across(col: usize, lane: f32, span: f32, days: usize) -> (String, String) {
    let days = days.max(1) as f32;
    let left = (col as f32 + lane) / days * 100.0;
    let width = span / days * 100.0;
    (format!("{left:.4}%"), format!("{width:.4}%"))
}
