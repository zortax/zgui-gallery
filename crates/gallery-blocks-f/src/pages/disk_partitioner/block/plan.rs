//! What the disks will look like once the pending operations are applied: the operations are
//! folded over the partitions as they are, and the gaps between the result are free space.

use super::data::DEVICES;
use super::model::{Op, OpKind, Part, Seg, SegKey};

/// The partitions after every operation in `ops`, in disk order. Every partition an operation
/// touches is marked pending.
pub fn preview(base: &[Part], ops: &[Op]) -> Vec<Part> {
    let mut parts = base.to_vec();
    for op in ops {
        if let OpKind::Create {
            number,
            start,
            size,
            fs,
            label,
        } = &op.kind
        {
            parts.push(Part {
                id: op.part,
                device: op.device,
                number: *number,
                start: *start,
                size: *size,
                used: fs.overhead(*size),
                fs: *fs,
                label: label.clone(),
                mount_point: String::new(),
                mounted: false,
                flags: "",
                pending: true,
                fresh: true,
            });
            continue;
        }
        if op.kind == OpKind::Delete {
            parts.retain(|p| p.id != op.part);
            continue;
        }
        let Some(part) = parts.iter_mut().find(|p| p.id == op.part) else {
            continue;
        };
        part.pending = true;
        match &op.kind {
            OpKind::Resize { to, .. } => (part.start, part.size) = *to,
            OpKind::Format { fs } => {
                part.fs = *fs;
                part.used = fs.overhead(part.size);
                if part.label.chars().count() > fs.label_max() {
                    part.label.clear();
                }
            }
            OpKind::Label { label } => part.label = label.clone(),
            _ => {}
        }
    }
    parts.sort_by_key(|p| (p.device, p.start));
    parts
}

/// One device's bar: its partitions in order, with the free space of at least a MiB between
/// them. Each gap is named after the partition before it, so dragging that partition's end
/// keeps the gap the same piece of the bar.
pub fn segments(device: usize, parts: &[Part]) -> Vec<Seg> {
    let (first, last) = DEVICES[device].usable();
    let mut out = Vec::new();
    let mut at = first;
    let mut after = 0;
    for part in parts.iter().filter(|p| p.device == device) {
        if part.start > at {
            out.push(free(device, after, at, part.start));
        }
        out.push(Seg {
            key: SegKey::Part(part.id),
            start: part.start,
            size: part.size,
            part: Some(part.clone()),
        });
        at = part.end();
        after = part.id;
    }
    if last > at {
        out.push(free(device, after, at, last));
    }
    out
}

fn free(device: usize, after: u32, start: u64, end: u64) -> Seg {
    Seg {
        key: SegKey::Free { device, after },
        start,
        size: end - start,
        part: None,
    }
}

/// How far a partition can move and grow: between the end of the partition before it and the
/// start of the one after, no smaller than what it holds and only as much as its file system
/// can be shrunk or grown.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Room {
    pub lo: u64,
    pub hi: u64,
    pub min: u64,
    pub max: u64,
}

pub fn room(parts: &[Part], id: u32) -> Option<Room> {
    let part = parts.iter().find(|p| p.id == id)?;
    let (first, last) = DEVICES[part.device].usable();
    let mine = parts.iter().filter(|p| p.device == part.device);
    let lo = mine
        .clone()
        .filter(|p| p.end() <= part.start)
        .map(Part::end)
        .max()
        .unwrap_or(first);
    let hi = mine
        .filter(|p| p.start >= part.end())
        .map(|p| p.start)
        .min()
        .unwrap_or(last);
    let min = if part.fs.can_shrink() {
        part.used.max(1)
    } else {
        part.size
    };
    let max = if part.fs.can_grow() {
        hi - lo
    } else {
        part.size
    };
    Some(Room { lo, hi, min, max })
}

/// The free space on a device after the pending operations.
pub fn free_space(device: usize, parts: &[Part]) -> u64 {
    segments(device, parts)
        .iter()
        .filter(|s| s.part.is_none())
        .map(|s| s.size)
        .sum()
}

/// The lowest partition number not taken on a device.
pub fn next_number(device: usize, parts: &[Part]) -> u32 {
    (1..)
        .find(|n| !parts.iter().any(|p| p.device == device && p.number == *n))
        .unwrap_or(1)
}
