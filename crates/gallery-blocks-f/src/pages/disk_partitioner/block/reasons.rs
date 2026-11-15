//! Why an operation cannot be done to what is selected. The toolbar disables its buttons with
//! the answer and shows it as their tooltip; the context menu disables its items.

use zgui::prelude::*;

use super::model::{Fs, SegKey};
use super::partitioner::Partitioner;
use super::plan::room;

/// Something the toolbar or the context menu can do to the selection.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Action {
    New,
    Delete,
    Resize,
    Format,
    Label,
    Check,
    Mount,
}

impl Partitioner {
    /// Why `action` cannot be done to the selection, or `None` when it can. The toolbar
    /// disables its buttons with this and shows it as their tooltip.
    pub fn why_not(self, action: Action) -> Option<String> {
        match self.selected.get() {
            Some(key) => self.why_not_for(key, action),
            None if action == Action::New => {
                Some("Select unallocated space to make a partition in it.".into())
            }
            None => Some("Select a partition first.".into()),
        }
    }

    /// Why `action` cannot be done to the piece `key` of the shown bar.
    pub fn why_not_for(self, key: SegKey, action: Action) -> Option<String> {
        let seg = self.seg(key);
        if action == Action::New {
            return match seg {
                Some(s) if s.part.is_none() => None,
                _ => Some("Select unallocated space to make a partition in it.".into()),
            };
        }
        let Some(part) = seg.and_then(|s| s.part) else {
            return Some("Select a partition first.".into());
        };
        let name = Self::name_of(&part);
        let fs = part.fs.name();
        if action == Action::Mount {
            return if part.runs_session() {
                Some(format!(
                    "/dev/{name} holds the running live session and cannot be unmounted."
                ))
            } else if part.pending {
                Some(format!(
                    "/dev/{name} has pending operations. Apply them first."
                ))
            } else if part.fs == Fs::Unformatted || part.mount_point.is_empty() {
                Some(format!("/dev/{name} has no file system to mount."))
            } else {
                None
            };
        }
        if part.mounted {
            return Some(match part.fs {
                _ if part.runs_session() => {
                    format!("/dev/{name} holds the running live session.")
                }
                Fs::Swap => format!("/dev/{name} is in use as swap. Turn swap off first."),
                _ => format!(
                    "/dev/{name} is mounted at {}. Unmount it first.",
                    part.mount_point
                ),
            });
        }
        match action {
            Action::Resize => {
                let r = self.preview.with(|p| room(p, part.id))?;
                if !part.fs.can_grow() && !part.fs.can_shrink() {
                    Some(format!("An {fs} file system cannot be resized."))
                } else if r.min == r.max && r.hi - r.lo == part.size {
                    Some(format!(
                        "There is no free space beside it, and {fs} cannot shrink."
                    ))
                } else {
                    None
                }
            }
            Action::Label if part.fs.label_max() == 0 => {
                Some("An unformatted partition has no label.".into())
            }
            Action::Check if !part.fs.holds_files() => {
                Some(format!("A {fs} partition has no file system to check."))
            }
            Action::Check if part.fs == Fs::Iso9660 => {
                Some("An iso9660 file system is read-only.".into())
            }
            _ => None,
        }
    }
}
