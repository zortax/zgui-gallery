//! Where events go: side by side when their times overlap, and in rows in the all-day lane.

use std::collections::HashMap;

use zgui_ui::prelude::Date;

use super::model::{AllDay, Event};

/// Where one timed event sits across its day's column, as fractions of the column.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Slot {
    /// Which of the shown days.
    pub col: usize,
    /// Its left edge, from 0 to 1.
    pub lane: f32,
    /// Its width, from 0 to 1.
    pub span: f32,
}

/// Lays every event on the shown `days` out the way week views do.
///
/// Events whose times overlap, directly or through a chain of others, form a cluster. Each event
/// of a cluster takes the leftmost sub-column that is free at its start, and the cluster is split
/// into as many equal sub-columns as it needed. Then each event widens to the right over
/// sub-columns that nothing it overlaps is in.
pub fn lay_out(events: &[Event], days: &[Date]) -> HashMap<u32, Slot> {
    let mut slots = HashMap::new();
    for (col, day) in days.iter().enumerate() {
        let mut today: Vec<&Event> = events.iter().filter(|e| e.day == *day).collect();
        today.sort_by_key(|e| (e.start, u16::MAX - e.end, e.id));
        let mut cluster: Vec<(&Event, usize)> = Vec::new();
        let mut columns: Vec<u16> = Vec::new();
        let mut reach = 0;
        for event in today {
            if !cluster.is_empty() && event.start >= reach {
                place(&cluster, columns.len(), col, &mut slots);
                cluster.clear();
                columns.clear();
            }
            let free = columns.iter().position(|end| *end <= event.start);
            let index = free.unwrap_or(columns.len());
            if index == columns.len() {
                columns.push(event.end);
            } else {
                columns[index] = event.end;
            }
            reach = if cluster.is_empty() {
                event.end
            } else {
                reach.max(event.end)
            };
            cluster.push((event, index));
        }
        if !cluster.is_empty() {
            place(&cluster, columns.len(), col, &mut slots);
        }
    }
    slots
}

fn place(cluster: &[(&Event, usize)], count: usize, col: usize, slots: &mut HashMap<u32, Slot>) {
    let width = 1.0 / count as f32;
    for (event, index) in cluster {
        let blocked = |sub: usize| {
            cluster
                .iter()
                .any(|(other, at)| *at == sub && other.start < event.end && event.start < other.end)
        };
        let mut reach = index + 1;
        while reach < count && !blocked(reach) {
            reach += 1;
        }
        slots.insert(
            event.id,
            Slot {
                col,
                lane: *index as f32 * width,
                span: (reach - index) as f32 * width,
            },
        );
    }
}

/// Where one all-day event sits in the lane: its first and last shown day, and its row.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Bar {
    pub id: u32,
    pub first: usize,
    pub last: usize,
    pub row: usize,
}

/// Stacks the all-day events that touch the shown `days` into rows, longest first, each in the
/// first row it fits in.
pub fn stack(items: &[AllDay], days: &[Date]) -> Vec<Bar> {
    let (Some(first), Some(last)) = (days.first(), days.last()) else {
        return Vec::new();
    };
    let mut shown: Vec<(&AllDay, usize, usize)> = items
        .iter()
        .filter(|item| item.from <= *last && item.to >= *first)
        .map(|item| {
            let from = (item.from.to_days() - first.to_days()).max(0) as usize;
            let to = (item.to.to_days() - first.to_days()).min(days.len() as i64 - 1) as usize;
            (item, from, to)
        })
        .collect();
    shown.sort_by_key(|(item, from, to)| (*from, usize::MAX - (to - from), item.id));
    let mut rows: Vec<usize> = Vec::new();
    shown
        .into_iter()
        .map(|(item, from, to)| {
            let row = rows
                .iter()
                .position(|end| *end < from)
                .unwrap_or(rows.len());
            if row == rows.len() {
                rows.push(to);
            } else {
                rows[row] = to;
            }
            Bar {
                id: item.id,
                first: from,
                last: to,
                row,
            }
        })
        .collect()
}
