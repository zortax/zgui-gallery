//! A photo's develop settings: one number per slider, the tone curve and the crop. An `Edit` is
//! plain `Copy` data, so the history keeps whole copies and undo is putting one back.

use super::curve::Curve;
use super::data::Photo;
use super::param::{ALL, Param};

/// The part of the photo that is kept, as fractions of its width and height.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Crop {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Crop {
    pub const FULL: Crop = Crop {
        x: 0.0,
        y: 0.0,
        w: 1.0,
        h: 1.0,
    };

    pub fn is_full(self) -> bool {
        self.w > 0.999 && self.h > 0.999
    }
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Edit {
    values: [f64; Param::COUNT],
    pub curve: Curve,
    pub crop: Crop,
}

impl Edit {
    /// The photo as it came off the card.
    pub fn as_shot(photo: &Photo) -> Self {
        let mut values = [0.0; Param::COUNT];
        for param in ALL {
            values[param as usize] = param.default_for(photo);
        }
        Self {
            values,
            curve: Curve::LINEAR,
            crop: Crop::FULL,
        }
    }

    pub fn get(&self, param: Param) -> f64 {
        self.values[param as usize]
    }

    pub fn set(&mut self, param: Param, value: f64) {
        self.values[param as usize] = param.clamp(value);
    }

    /// The settings that differ between two edits, in panel order.
    pub fn changed(&self, other: &Edit) -> impl Iterator<Item = Param> + '_ {
        let other = *other;
        ALL.into_iter()
            .filter(move |&p| (self.get(p) - other.get(p)).abs() > 1e-9)
    }
}
