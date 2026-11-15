//! Queuing operations, taking the last one back, and why an operation cannot be queued for
//! what is selected. Nothing here touches a disk: only Apply does.

use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::data::DEVICES;
use super::format;
use super::model::{Fs, Op, OpKind, Part, SegKey};
use super::partitioner::Partitioner;
use super::plan::next_number;
use super::reasons::Action;

impl Partitioner {
    /// A partition's kernel name: `nvme0n1p3`.
    pub fn name_of(part: &Part) -> String {
        DEVICES[part.device].part_name(part.number)
    }

    fn push(self, device: usize, part: u32, kind: OpKind, title: String) {
        let id = self.fresh_id();
        self.ops.update(|ops| {
            ops.push(Op {
                id,
                device,
                part,
                kind,
                title,
            })
        });
        self.follow_queue();
    }

    /// Makes a partition at the start of the selected free space.
    pub fn queue_create(self, size: u64, fs: Fs, label: String) {
        let Some(seg) = self.selected_seg().filter(|s| s.part.is_none()) else {
            return;
        };
        let device = self.device.get_untracked();
        let number = self.preview.with_untracked(|p| next_number(device, p));
        let id = self.fresh_id();
        let name = DEVICES[device].part_name(number);
        let title = format!("Create /dev/{name} ({}, {})", fs.name(), format::size(size));
        let kind = OpKind::Create {
            number,
            start: seg.start,
            size: size.min(seg.size),
            fs,
            label,
        };
        self.push(device, id, kind, title);
        self.selected.set(Some(SegKey::Part(id)));
    }

    pub fn queue_delete(self) {
        if self.why_not(Action::Delete).is_some() {
            return;
        }
        let Some(part) = self.selected_part() else {
            return;
        };
        let title = format!(
            "Delete /dev/{} ({}, {})",
            Self::name_of(&part),
            part.fs.name(),
            format::size(part.size)
        );
        self.push(part.device, part.id, OpKind::Delete, title);
        self.select_at(part.start);
    }

    /// Moves or resizes a partition to `to` (start, size).
    pub fn queue_resize(self, id: u32, to: (u64, u64)) {
        let Some(part) = self
            .preview
            .with_untracked(|p| p.iter().find(|p| p.id == id).cloned())
        else {
            return;
        };
        let from = (part.start, part.size);
        if from == to {
            return;
        }
        let name = Self::name_of(&part);
        let title = match (from.0 == to.0, from.1.cmp(&to.1)) {
            (true, order) => format!(
                "{} /dev/{name} from {} to {}",
                if order.is_lt() { "Grow" } else { "Shrink" },
                format::size(from.1),
                format::size(to.1)
            ),
            (false, core::cmp::Ordering::Equal) => format!(
                "Move /dev/{name} {} to the {}",
                format::size(from.0.abs_diff(to.0)),
                if to.0 < from.0 { "left" } else { "right" }
            ),
            (false, _) => format!(
                "Move and resize /dev/{name} from {} to {}",
                format::size(from.1),
                format::size(to.1)
            ),
        };
        self.push(part.device, id, OpKind::Resize { from, to }, title);
    }

    pub fn queue_format(self, fs: Fs) {
        if self.why_not(Action::Format).is_some() {
            return;
        }
        let Some(part) = self.selected_part() else {
            return;
        };
        let title = format!("Format /dev/{} as {}", Self::name_of(&part), fs.name());
        self.push(part.device, part.id, OpKind::Format { fs }, title);
    }

    pub fn queue_label(self, id: u32, label: String) {
        let Some(part) = self.part(id) else { return };
        if part.label == label {
            return;
        }
        let name = Self::name_of(&part);
        let title = match label.is_empty() {
            true => format!("Clear the file system label on /dev/{name}"),
            false => format!("Set the file system label on /dev/{name} to “{label}”"),
        };
        self.push(part.device, id, OpKind::Label { label }, title);
    }

    pub fn queue_check(self) {
        if self.why_not(Action::Check).is_some() {
            return;
        }
        let Some(part) = self.selected_part() else {
            return;
        };
        let title = format!(
            "Check and repair the {} file system on /dev/{}",
            part.fs.name(),
            Self::name_of(&part)
        );
        self.push(part.device, part.id, OpKind::Check, title);
    }

    /// Takes the last operation back.
    pub fn undo(self) {
        let Some(op) = self.ops.with_untracked(|ops| ops.last().cloned()) else {
            return;
        };
        let at = self
            .selected_seg()
            .map(|s| s.start)
            .or_else(|| self.part(op.part).map(|p| p.start));
        self.ops.update(|ops| {
            ops.pop();
        });
        if self.device.get_untracked() != op.device {
            self.show_device(op.device);
        } else if self.selected_seg().is_none()
            && let Some(at) = at
        {
            self.select_at(at);
        }
    }

    pub fn clear(self) {
        let at = self.selected_seg().map(|s| s.start);
        self.ops.set(Vec::new());
        if self.selected_seg().is_none()
            && let Some(at) = at
        {
            self.select_at(at);
        }
    }

    /// Mounts or unmounts the selected partition (for swap, turns it on or off). Unlike the
    /// queued operations this happens at once, as it does in every partition editor.
    pub fn toggle_mount(self) {
        if self.why_not(Action::Mount).is_some() {
            return;
        }
        let Some(part) = self.selected_part() else {
            return;
        };
        self.base.update(|parts| {
            if let Some(p) = parts.iter_mut().find(|p| p.id == part.id) {
                p.mounted = !p.mounted;
            }
        });
        let name = Self::name_of(&part);
        let note = match (part.fs, part.mounted) {
            (Fs::Swap, false) => format!("Swap on /dev/{name} is in use"),
            (Fs::Swap, true) => format!("Swap on /dev/{name} is off"),
            (_, false) => format!("Mounted /dev/{name} at {}", part.mount_point),
            (_, true) => format!("Unmounted /dev/{name}"),
        };
        if let Some(toasts) = self.toasts.get_value() {
            toasts.push(Toast::new(note));
        }
    }

    /// Scrolls the pending list to its newest operation.
    fn follow_queue(self) {
        let end = zgui::geom::Point::new(zgui::geom::DevicePx(0.0), zgui::geom::DevicePx(1.0e9));
        self.queue_port
            .scroll_to(ScrollTarget::Offset(end), ScrollBehavior::Smooth);
    }
}
