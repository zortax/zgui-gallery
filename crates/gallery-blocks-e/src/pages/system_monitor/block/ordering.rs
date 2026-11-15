use std::cmp::Ordering;

use super::columns::{Column, Sort};
use super::data::PROCESSES;
use super::live::Live;

/// One row of the table: which process, and how deep in the tree it sits.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Slot {
    pub index: usize,
    pub depth: u8,
}

/// What decides which processes are shown.
pub struct Filter<'a> {
    pub query: &'a str,
    pub tree: bool,
    pub collapsed: &'a [u32],
    pub ended: &'a [u32],
}

impl Filter<'_> {
    fn alive(&self, index: usize) -> bool {
        !self.ended.contains(&PROCESSES[index].pid)
    }

    fn matches(&self, index: usize) -> bool {
        let p = &PROCESSES[index];
        let query = self.query.trim().to_lowercase();
        query.is_empty()
            || p.name.to_lowercase().contains(&query)
            || p.user.contains(&query)
            || p.command.to_lowercase().contains(&query)
            || p.pid.to_string().starts_with(&query)
    }

    /// In a tree, a process is shown when it or anything under it matches.
    fn shown(&self, index: usize) -> bool {
        self.alive(index)
            && (self.matches(index) || children(index).into_iter().any(|c| self.shown(c)))
    }
}

/// The processes whose parent is `index`.
pub fn children(index: usize) -> Vec<usize> {
    let pid = PROCESSES[index].pid;
    (0..PROCESSES.len())
        .filter(|&i| PROCESSES[i].parent == Some(pid))
        .collect()
}

/// Compares two processes by the value the table shows, so two rows that read the same
/// never trade places; the process ID breaks ties.
fn compare(live: &Live, sort: Sort, a: usize, b: usize) -> Ordering {
    let (pa, pb) = (&PROCESSES[a], &PROCESSES[b]);
    let (sa, sb) = (&live.processes[a], &live.processes[b]);
    let shown = |v: f64| (v * 10.0).round() as i64;
    let order = match sort.column {
        Column::Name => pa.name.to_lowercase().cmp(&pb.name.to_lowercase()),
        Column::User => pa.user.cmp(pb.user),
        Column::Cpu => shown(sa.cpu).cmp(&shown(sb.cpu)),
        Column::Memory => shown(sa.memory).cmp(&shown(sb.memory)),
        Column::Pid => pa.pid.cmp(&pb.pid),
    };
    let order = if sort.descending {
        order.reverse()
    } else {
        order
    };
    order.then(pa.pid.cmp(&pb.pid))
}

/// The rows of the table, in order.
///
/// As a tree, each process sits under its parent and siblings are sorted among themselves;
/// flat, every process is sorted against every other.
pub fn arrange(live: &Live, sort: Sort, filter: &Filter<'_>) -> Vec<Slot> {
    let mut rows = Vec::new();
    if filter.tree {
        let mut roots: Vec<usize> = (0..PROCESSES.len())
            .filter(|&i| PROCESSES[i].parent.is_none() && filter.shown(i))
            .collect();
        roots.sort_by(|&a, &b| compare(live, sort, a, b));
        for root in roots {
            visit(live, sort, filter, root, 0, &mut rows);
        }
    } else {
        let mut all: Vec<usize> = (0..PROCESSES.len())
            .filter(|&i| filter.alive(i) && filter.matches(i))
            .collect();
        all.sort_by(|&a, &b| compare(live, sort, a, b));
        rows.extend(all.into_iter().map(|index| Slot { index, depth: 0 }));
    }
    rows
}

fn visit(
    live: &Live,
    sort: Sort,
    filter: &Filter<'_>,
    index: usize,
    depth: u8,
    rows: &mut Vec<Slot>,
) {
    rows.push(Slot { index, depth });
    // A search shows every match, even inside a collapsed branch.
    let searching = !filter.query.trim().is_empty();
    if filter.collapsed.contains(&PROCESSES[index].pid) && !searching {
        return;
    }
    let mut kids: Vec<usize> = children(index)
        .into_iter()
        .filter(|&c| filter.shown(c))
        .collect();
    kids.sort_by(|&a, &b| compare(live, sort, a, b));
    for kid in kids {
        visit(live, sort, filter, kid, depth + 1, rows);
    }
}
