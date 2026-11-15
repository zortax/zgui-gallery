//! What is wrong with the Resize/Move and Label dialogs, and what they queue.

use zgui::prelude::*;

use super::drafts::label_problem;
use super::format;
use super::model::Fs;
use super::partitioner::Partitioner;
use super::plan::room;
use super::reasons::Action;

impl Partitioner {
    pub fn open_resize(self) {
        if self.why_not(Action::Resize).is_some() {
            return;
        }
        let Some(part) = self.selected_part() else {
            return;
        };
        let d = self.drafts;
        d.target.set(Some(part.id));
        d.room
            .set(self.preview.with_untracked(|p| room(p, part.id)));
        let lo = d.room.get_untracked().map_or(part.start, |r| r.lo);
        d.before_text.set(format::group(part.start - lo));
        d.resize.set(part.size as f64);
        d.resize_text.set(format::group(part.size));
        d.resize_open.set(true);
    }

    /// Where the Resize/Move dialog puts the partition (start, size), or what is wrong.
    pub fn resize_to(self) -> Result<(u64, u64), String> {
        let d = self.drafts;
        let Some(r) = d.room.get() else {
            return Err(String::new());
        };
        let (Some(before), Some(size)) = (
            format::parse_mib(&d.before_text.get()),
            format::parse_mib(&d.resize_text.get()),
        ) else {
            return Err("Type sizes as whole numbers of MiB.".into());
        };
        if size < r.min || size > r.max {
            return Err(format!(
                "The size must be from {} to {}.",
                format::group(r.min),
                format::mib(r.max)
            ));
        }
        if before + size > r.hi - r.lo {
            return Err(format!(
                "Before plus size can be at most {}.",
                format::mib(r.hi - r.lo)
            ));
        }
        Ok((r.lo + before, size))
    }

    pub fn confirm_resize(self) {
        let d = self.drafts;
        let (Some(id), Ok(to)) = (d.target.get_untracked(), self.resize_to()) else {
            return;
        };
        self.queue_resize(id, to);
        d.resize_open.set(false);
    }

    pub fn open_label(self) {
        if self.why_not(Action::Label).is_some() {
            return;
        }
        let Some(part) = self.selected_part() else {
            return;
        };
        let d = self.drafts;
        d.target.set(Some(part.id));
        d.rename.set(part.label.clone());
        d.label_open.set(true);
    }

    /// The file system of the partition being labelled.
    pub fn label_fs(self) -> Fs {
        self.drafts
            .target
            .get()
            .and_then(|id| self.part(id))
            .map_or(Fs::Ext4, |p| p.fs)
    }

    pub fn rename_problem(self) -> Option<String> {
        label_problem(&self.drafts.rename.get(), self.label_fs())
    }

    pub fn confirm_label(self) {
        let d = self.drafts;
        let Some(id) = d.target.get_untracked() else {
            return;
        };
        if self.rename_problem().is_some() {
            return;
        }
        self.queue_label(id, d.rename.get_untracked().trim().to_owned());
        d.label_open.set(false);
    }
}
