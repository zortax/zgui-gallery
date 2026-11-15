//! What the New, Resize/Move and Label dialogs hold while they are open, and, for New, what is
//! wrong with it (`edit_drafts.rs` has the other two). Each dialog's numbers live twice, as a
//! slider's value and as the text of a field; the slider writes the text, and text that reads
//! as a number in range moves the slider.

use zgui::prelude::*;

use super::format;
use super::model::Fs;
use super::partitioner::Partitioner;
use super::plan::Room;

#[derive(Copy, Clone)]
pub struct Drafts {
    pub new_open: RwSignal<bool, LocalStorage>,
    pub resize_open: RwSignal<bool, LocalStorage>,
    pub label_open: RwSignal<bool, LocalStorage>,
    pub confirm_open: RwSignal<bool, LocalStorage>,
    /// New: the free space it is made in, its size, file system and label.
    pub free: RwSignal<u64, LocalStorage>,
    pub size: RwSignal<f64, LocalStorage>,
    pub size_text: RwSignal<String, LocalStorage>,
    pub fs: RwSignal<String, LocalStorage>,
    pub label: RwSignal<String, LocalStorage>,
    /// Resize/Move and Label: which partition, and its room.
    pub target: RwSignal<Option<u32>, LocalStorage>,
    pub room: RwSignal<Option<Room>, LocalStorage>,
    pub before_text: RwSignal<String, LocalStorage>,
    pub resize: RwSignal<f64, LocalStorage>,
    pub resize_text: RwSignal<String, LocalStorage>,
    pub rename: RwSignal<String, LocalStorage>,
}

impl Drafts {
    pub fn new() -> Self {
        let text = || RwSignal::new_local(String::new());
        Self {
            new_open: RwSignal::new_local(false),
            resize_open: RwSignal::new_local(false),
            label_open: RwSignal::new_local(false),
            confirm_open: RwSignal::new_local(false),
            free: RwSignal::new_local(0),
            size: RwSignal::new_local(0.0),
            size_text: text(),
            fs: RwSignal::new_local(Fs::Ext4.name().to_owned()),
            label: text(),
            target: RwSignal::new_local(None),
            room: RwSignal::new_local(None),
            before_text: text(),
            resize: RwSignal::new_local(0.0),
            resize_text: text(),
            rename: text(),
        }
    }

    pub fn fs(self) -> Fs {
        Fs::from_name(&self.fs.get()).unwrap_or(Fs::Ext4)
    }
}

/// What is wrong with a label for a file system, if anything.
pub(super) fn label_problem(label: &str, fs: Fs) -> Option<String> {
    let max = fs.label_max();
    let count = label.chars().count();
    if max == 0 && count > 0 {
        Some(format!("An {} partition cannot have a label.", fs.name()))
    } else if count > max {
        Some(format!(
            "A {} label can be at most {max} characters; this one is {count}.",
            fs.name()
        ))
    } else {
        None
    }
}

impl Partitioner {
    pub fn open_new(self) {
        let Some(seg) = self.selected_seg().filter(|s| s.part.is_none()) else {
            return;
        };
        let d = self.drafts;
        d.free.set(seg.size);
        d.size.set(seg.size as f64);
        d.size_text.set(format::group(seg.size));
        d.label.set(String::new());
        d.new_open.set(true);
    }

    /// What the size field says, when it is a size that fits.
    pub fn new_size(self) -> Result<u64, String> {
        let free = self.drafts.free.get();
        match format::parse_mib(&self.drafts.size_text.get()) {
            None => Err("Type the size as a whole number of MiB.".into()),
            Some(n) if n == 0 || n > free => Err(format!(
                "The size must be between 1 and {} MiB.",
                format::group(free)
            )),
            Some(n) => Ok(n),
        }
    }

    pub fn new_problem(self) -> Option<String> {
        let size = self.new_size().err();
        size.or_else(|| label_problem(&self.drafts.label.get(), self.drafts.fs()))
    }

    pub fn confirm_new(self) {
        let d = self.drafts;
        if self.new_problem().is_some() {
            return;
        }
        let Ok(size) = self.new_size() else { return };
        let fs = d.fs();
        let label = match fs.label_max() {
            0 => String::new(),
            _ => d.label.get_untracked().trim().to_owned(),
        };
        self.queue_create(size, fs, label);
        d.new_open.set(false);
    }

    /// The hint under the New dialog's fields while nothing is wrong.
    pub fn new_hint(self) -> String {
        let fs = self.drafts.fs();
        match fs.label_max() {
            0 => format!(
                "Up to {} free. An unformatted partition has no label.",
                format::mib(self.drafts.free.get())
            ),
            max => format!(
                "Up to {} free. A {} label holds up to {max} characters.",
                format::mib(self.drafts.free.get()),
                fs.name()
            ),
        }
    }
}
