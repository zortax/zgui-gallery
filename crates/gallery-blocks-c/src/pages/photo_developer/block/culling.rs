use zgui::prelude::*;

use super::darkroom::Darkroom;
use super::data::PHOTOS;
use super::marks::{ColorLabel, Flag};

/// Moving through the catalogue and marking photos, which is not part of any history.
impl Darkroom {
    /// Shows another photo. Its settings and history are where they were left.
    pub fn select(self, photo: usize) {
        if photo >= PHOTOS.len() || photo == self.current.get_untracked() {
            return;
        }
        self.commit();
        self.current.set(photo);
        self.focus.set((0.5, 0.5));
    }

    pub fn step_photo(self, by: isize) {
        let at = self.current.get_untracked() as isize + by;
        self.select(at.clamp(0, PHOTOS.len() as isize - 1) as usize);
    }

    pub fn set_stars(self, stars: u8) {
        let at = self.current.get_untracked();
        self.marks.update(|marks| marks[at].stars = stars.min(5));
    }

    /// Sets the colour label, or clears it when the photo already has that one.
    pub fn toggle_label(self, label: ColorLabel) {
        let at = self.current.get_untracked();
        self.marks.update(|marks| {
            let mark = &mut marks[at];
            mark.label = (mark.label != Some(label)).then_some(label);
        });
    }

    pub fn set_flag(self, flag: Flag) {
        let at = self.current.get_untracked();
        self.marks.update(|marks| marks[at].flag = flag);
    }
}
