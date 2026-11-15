use zgui::prelude::*;

use super::darkroom::Darkroom;
use super::data::{self, PHOTOS};
use super::edit::{Crop, Edit};
use super::modes::{Aspect, Zoom};
use super::param::Param;

/// Changing a photo's settings. Everything here acts on the photo in the viewer.
impl Darkroom {
    /// Changes the photo's settings without recording a step: a drag calls this on every
    /// move and [`commit`](Self::commit)s once, at the end.
    pub fn update(self, change: impl FnOnce(&mut Edit)) {
        let at = self.current.get_untracked();
        self.edits.update(|edits| change(&mut edits[at]));
    }

    pub fn set(self, param: Param, value: f64) {
        self.update(|edit| edit.set(param, value));
    }

    pub fn set_crop(self, crop: Crop) {
        self.update(|edit| edit.crop = crop);
    }

    /// Puts one setting back to how the photo was shot, as a step of its own.
    pub fn reset(self, param: Param) {
        self.commit();
        let value = self.default_value_untracked(param);
        self.set(param, value);
        self.commit();
    }

    fn default_value_untracked(self, param: Param) -> f64 {
        param.default_for(&PHOTOS[self.current.get_untracked()])
    }

    /// Puts every setting in `params` back, recorded as one step with the given name.
    pub fn reset_many(self, params: &[Param], label: &str) {
        self.commit();
        self.update(|edit| {
            for &param in params {
                edit.set(param, self.default_value_untracked(param));
            }
        });
        self.commit_as(label, "");
    }

    pub fn reset_all(self) {
        self.commit();
        let photo = &PHOTOS[self.current.get_untracked()];
        self.update(|edit| *edit = Edit::as_shot(photo));
        self.commit_as("Reset all", "");
    }

    /// Lightroom's Auto: brings the average tone to the middle and opens up the ends.
    pub fn auto_tone(self) {
        self.commit();
        let photo = &PHOTOS[self.current.get_untracked()];
        let mean: f64 = photo.tones.iter().map(|t| t.at * t.weight).sum::<f64>()
            / photo.tones.iter().map(|t| t.weight).sum::<f64>();
        self.update(|edit| {
            edit.set(
                Param::Exposure,
                (0.42 / mean.max(0.02)).log2().clamp(-2.0, 2.5),
            );
            edit.set(Param::Contrast, 12.0);
            edit.set(Param::Highlights, -28.0);
            edit.set(Param::Shadows, 22.0);
            edit.set(Param::Whites, 8.0);
            edit.set(Param::Blacks, -10.0);
            edit.set(Param::Vibrance, 14.0);
        });
        self.commit_as("Auto tone", "");
    }

    pub fn toggle_crop(self) {
        let entering = !self.cropping.get_untracked();
        if entering {
            self.zoom.set(Zoom::Fit);
        } else {
            self.commit();
        }
        self.cropping.set(entering);
    }

    /// Holds the crop to a shape, keeping its centre and as much of its area as fits.
    pub fn set_aspect(self, aspect: Aspect) {
        self.aspect.set(aspect);
        let Some(ratio) = aspect.ratio() else { return };
        let (pw, ph) = data::PREVIEW;
        let crop = self.edit_untracked().crop;
        let (cx, cy) = (crop.x + crop.w / 2.0, crop.y + crop.h / 2.0);
        let area = (crop.w * pw) * (crop.h * ph);
        let mut w = (area * ratio).sqrt();
        let mut h = w / ratio;
        let fit = (pw / w).min(ph / h).min(1.0);
        w *= fit;
        h *= fit;
        let (w, h) = (w / pw, h / ph);
        let x = (cx - w / 2.0).clamp(0.0, 1.0 - w);
        let y = (cy - h / 2.0).clamp(0.0, 1.0 - h);
        self.set_crop(Crop { x, y, w, h });
        self.commit();
    }
}
