use zgui::prelude::*;

use super::book::Book;
use super::data::{SIZE_RANGE, Spec, feature};

/// The face the specimen is set in: size, weight, italic, spacing and features.
impl Book {
    pub fn set_size(self, size: f64) {
        let size = size.round().clamp(SIZE_RANGE.0, SIZE_RANGE.1);
        if self.size.get_untracked() != size {
            self.size.set(size);
        }
    }

    /// Takes the weight only where the selected family has it.
    pub fn set_weight(self, weight: u16) {
        if self.spec_untracked().weights.contains(&weight) {
            self.weight.set(weight);
        }
    }

    pub fn set_italic(self, on: bool) {
        self.italic.set(on);
    }

    pub fn set_leading(self, leading: f64) {
        self.leading.set((leading * 20.0).round() / 20.0);
    }

    pub fn set_tracking(self, tracking: f64) {
        self.tracking.set((tracking * 100.0).round() / 100.0);
    }

    fn spec_untracked(self) -> &'static Spec {
        &super::data::FAMILIES[self.selected.get_untracked()]
    }

    /// Whether the family has an italic at the weight, so the italic button can be pressed.
    pub fn italic_available(self) -> bool {
        self.spec().has_italic(self.weight.get())
    }

    /// Whether the specimen is set in italic: asked for, and there to be had.
    pub fn italic_shown(self) -> bool {
        self.italic.get() && self.italic_available()
    }

    /// Whether a feature is on, after the user's switches.
    pub fn feature_on(self, tag: &'static str) -> bool {
        feature(tag).1 != self.flipped.with(|f| f.contains(&tag))
    }

    pub fn toggle_feature(self, tag: &'static str) {
        self.flipped
            .update(|f| match f.iter().position(|t| *t == tag) {
                Some(at) => {
                    f.remove(at);
                }
                None => f.push(tag),
            });
    }

    /// The `font-feature-settings` the switches add up to.
    pub fn feature_settings(self) -> String {
        let settings: Vec<String> = self.flipped.with(|f| {
            f.iter()
                .map(|tag| format!("\"{tag}\" {}", u8::from(!feature(tag).1)))
                .collect()
        });
        if settings.is_empty() {
            "normal".to_owned()
        } else {
            settings.join(", ")
        }
    }

    /// `48 px / 1.20 / +0.00 em`: the setting, in a fixed format.
    pub fn setting(self) -> String {
        format!(
            "{:>3} px / {:.2} / {:+.2} em",
            self.size.get(),
            self.leading.get(),
            self.tracking.get()
        )
    }
}
