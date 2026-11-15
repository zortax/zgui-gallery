//! Pointer gestures on the grid: drawing a new event, carrying one to another time or day, and
//! pulling its bottom edge. The box of day columns captures the pointer for every press, so all
//! three are worked out here from window positions alone.

use zgui::prelude::*;

use super::planner::{Gesture, HOUR, Live, Planner};
use super::time::{self, SNAP};

/// How far the pointer must travel before a press on an event is a drag rather than a click.
const SLOP: f32 = 4.0;

/// Which part of an event was pressed.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Grip {
    Body,
    Bottom,
}

/// What a press landed on.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Pressed {
    Empty,
    Event(u32, Grip),
}

/// A press in progress: what it landed on, where, and whether it has moved yet.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Press {
    pub what: Pressed,
    pub x: f32,
    pub y: f32,
    /// The column and minute under the press.
    pub col: usize,
    pub minute: f32,
    pub moved: bool,
}

impl Planner {
    /// The day column and minute under a window position, in CSS pixels. A position past the
    /// grid answers the nearest column, so a drag can run off the edge and keep going.
    pub fn spot(self, x: f32, y: f32) -> Option<(usize, f32)> {
        let scale = self.canvas.scale();
        let bounds = self.canvas.window_bounds()?;
        let left = bounds.origin.x.0 / scale;
        let top = bounds.origin.y.0 / scale;
        let width = bounds.size.width.0 / scale;
        let days = self.days_untracked().len();
        let col = ((x - left) / width * days as f32).floor();
        let col = col.clamp(0.0, (days - 1) as f32) as usize;
        Some((col, ((y - top) / HOUR * 60.0).clamp(0.0, 1440.0)))
    }

    /// An event's body or its bottom edge was pressed. The edge hears the press first and the
    /// body after it, so the first to claim it keeps it; the grid hears it last and sees that it
    /// is taken.
    pub fn press_event(self, id: u32, grip: Grip, x: f32, y: f32) {
        if !self.is_pressed() {
            self.begin(Pressed::Event(id, grip), x, y);
        }
    }

    /// The grid was pressed. On empty space that starts a new event.
    pub fn press_grid(self, x: f32, y: f32) {
        if !self.is_pressed() {
            self.begin(Pressed::Empty, x, y);
        }
        self.port.focus();
    }

    fn begin(self, what: Pressed, x: f32, y: f32) {
        let Some((col, minute)) = self.spot(x, y) else {
            return;
        };
        self.pointer.set_value((x, y));
        self.press.set_value(Some(Press {
            what,
            x,
            y,
            col,
            minute,
            moved: false,
        }));
    }

    /// The pointer moved while pressed.
    pub fn drag(self, x: f32, y: f32) {
        let Some(mut press) = self.press.get_value() else {
            return;
        };
        self.pointer.set_value((x, y));
        if !press.moved {
            if (x - press.x).hypot(y - press.y) < SLOP {
                return;
            }
            press.moved = true;
            self.press.set_value(Some(press));
            if let Pressed::Event(id, _) = press.what {
                self.close_editor();
                self.selected.set(Some(id));
            }
        }
        let Some((col, minute)) = self.spot(x, y) else {
            return;
        };
        let live = match press.what {
            Pressed::Empty => {
                // From the slot pressed to the slot under the pointer, either way up.
                let (a, b) = (press.minute.min(minute), press.minute.max(minute));
                let top = time::snap_down(a);
                let bottom = time::snap(b).max(top + SNAP).min(1440);
                Some(Live {
                    gesture: Gesture::Create,
                    col: press.col,
                    top: f32::from(top.min(1440 - SNAP)),
                    bottom: f32::from(bottom),
                })
            }
            Pressed::Event(id, Grip::Body) => self.event(Some(id)).map(|event| {
                let length = f32::from(event.length());
                let top =
                    (f32::from(event.start) + minute - press.minute).clamp(0.0, 1440.0 - length);
                Live {
                    gesture: Gesture::Move(id),
                    col,
                    top,
                    bottom: top + length,
                }
            }),
            Pressed::Event(id, Grip::Bottom) => self.event(Some(id)).map(|event| {
                let shortest = f32::from(event.start + SNAP);
                Live {
                    gesture: Gesture::Resize(id),
                    col: press.col,
                    top: f32::from(event.start),
                    bottom: minute.clamp(shortest, 1440.0),
                }
            }),
        };
        self.live.set(live);
        self.scroll_past_edge();
    }

    /// The pointer was let go: the drag lands, snapped, or a press that never moved is a click.
    pub fn release(self) {
        let press = self.press.get_value();
        let live = self.live.get_untracked();
        self.press.set_value(None);
        self.edge_scroll.set_value(None);
        self.live.set(None);
        let Some(press) = press else { return };
        let days = self.days_untracked();
        match (press.what, live) {
            (_, Some(live)) if press.moved => {
                let (start, end) = live.snapped();
                let day = days[live.col.min(days.len() - 1)];
                match live.gesture {
                    Gesture::Create => {
                        let id = self.create(day, start, end);
                        self.open_editor(id);
                    }
                    Gesture::Move(id) => self.move_to(id, day, start),
                    Gesture::Resize(id) => self.resize(id, end),
                }
            }
            (Pressed::Event(id, _), _) if !press.moved => self.open_editor(id),
            (Pressed::Empty, _) => {
                self.close_editor();
                self.selected.set(None);
            }
            _ => {}
        }
    }

    /// A double press on empty space: an hour from the half-hour pressed.
    pub fn create_at(self, x: f32, y: f32) {
        let Some((col, minute)) = self.spot(x, y) else {
            return;
        };
        let days = self.days_untracked();
        let start = (time::snap_down(minute) / 30 * 30).min(1380);
        let id = self.create(days[col], start, start + 60);
        self.open_editor(id);
    }

    pub fn is_pressed(self) -> bool {
        self.press.get_value().is_some()
    }
}
