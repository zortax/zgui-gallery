use gallery_kit::icons::lucide;
use zgui::prelude::*;

use super::shell::Shell;

/// The icons of the slots that follow a level or a state, each in the order of its slot.
pub const VOLUME_ICONS: &[&str] = &[
    lucide::VOLUME_X,
    lucide::VOLUME,
    lucide::VOLUME_1,
    lucide::VOLUME_2,
];
pub const BRIGHTNESS_ICONS: &[&str] = &[lucide::SUN_DIM, lucide::SUN_MEDIUM, lucide::SUN];
pub const BATTERY_ICONS: &[&str] = &[
    lucide::BATTERY_WARNING,
    lucide::BATTERY_LOW,
    lucide::BATTERY_MEDIUM,
    lucide::BATTERY_FULL,
];
pub const BELL_ICONS: &[&str] = &[lucide::BELL, lucide::BELL_DOT, lucide::BELL_OFF];

/// A level in thirds: 0 below a third, 1 below two thirds, 2 above.
fn third(percent: f64) -> usize {
    if percent < 100.0 / 3.0 {
        0
    } else if percent < 200.0 / 3.0 {
        1
    } else {
        2
    }
}

/// Which icon each indicator shows.
impl Shell {
    pub fn volume_icon(self) -> usize {
        let volume = self.volume.get();
        if self.muted.get() || volume <= 0.0 {
            0
        } else {
            1 + third(volume)
        }
    }

    pub fn brightness_icon(self) -> usize {
        third(self.brightness.get())
    }

    pub fn battery_icon(self) -> usize {
        match self.charge.get() {
            c if c < 10.0 => 0,
            c if c < 35.0 => 1,
            c if c < 75.0 => 2,
            _ => 3,
        }
    }

    /// A plain bell, a bell with a dot while notifications wait, a struck one while they are
    /// silenced.
    pub fn bell_icon(self) -> usize {
        if self.dnd.get() {
            2
        } else if self.inbox.count() > 0 {
            1
        } else {
            0
        }
    }
}
