//! Walking the selection with the arrow keys, over the events on screen.

use zgui::prelude::*;

use super::planner::Planner;

/// An event on screen, as the keys see it: its day column, its start, and its id.
type Stop = (usize, u16, u32);

impl Planner {
    /// The events of shown calendars on the days on screen, day by day and by start.
    fn stops(self) -> Vec<Stop> {
        let days = self.days_untracked();
        let shown = self.shown.get_untracked();
        let mut stops: Vec<(usize, u16, u16, u32)> = self.events.with_untracked(|events| {
            events
                .iter()
                .filter(|e| shown[e.cal.index()])
                .filter_map(|e| {
                    let col = days.iter().position(|day| *day == e.day)?;
                    Some((col, e.start, e.end, e.id))
                })
                .collect()
        });
        stops.sort();
        stops
            .into_iter()
            .map(|(col, start, _, id)| (col, start, id))
            .collect()
    }

    fn select_stop(self, (_, start, id): Stop) {
        self.selected.set(Some(id));
        self.reveal(f32::from(start));
    }

    /// The first event on screen, or the last.
    pub fn select_end(self, first: bool) {
        let stops = self.stops();
        let end = if first { stops.first() } else { stops.last() };
        if let Some(stop) = end.copied() {
            self.select_stop(stop);
        }
    }

    /// The event after the selected one, or before it, going on into the next day. With nothing
    /// selected, the first or the last.
    pub fn select_step(self, forward: bool) {
        let stops = self.stops();
        let at = self
            .selected
            .get_untracked()
            .and_then(|id| stops.iter().position(|stop| stop.2 == id));
        let next = match at {
            Some(at) if forward => stops.get(at + 1),
            Some(at) => at.checked_sub(1).and_then(|at| stops.get(at)),
            None if forward => stops.first(),
            None => stops.last(),
        };
        if let Some(stop) = next.copied() {
            self.select_stop(stop);
        }
    }

    /// The event nearest in time on the closest day before or after the selected event's that
    /// has any.
    pub fn select_across(self, by: i32) {
        let stops = self.stops();
        let Some(&(col, start, _)) = self
            .selected
            .get_untracked()
            .and_then(|id| stops.iter().find(|stop| stop.2 == id))
        else {
            return self.select_end(by > 0);
        };
        let ahead = |other: usize| {
            if by > 0 { other > col } else { other < col }
        };
        let Some(day) = stops
            .iter()
            .map(|stop| stop.0)
            .filter(|other| ahead(*other))
            .min_by_key(|other| other.abs_diff(col))
        else {
            return;
        };
        let nearest = stops
            .iter()
            .filter(|stop| stop.0 == day)
            .min_by_key(|stop| stop.1.abs_diff(start))
            .copied();
        if let Some(stop) = nearest {
            self.select_stop(stop);
        }
    }
}
