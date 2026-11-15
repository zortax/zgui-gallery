//! How an edit is drawn. The sliders do not process pixels: they become one CSS `filter` chain
//! on the image (brightness, contrast, saturate, hue-rotate, sepia, blur) and a few overlays
//! blended onto it with `mix-blend-mode`: a grey `screen` layer that lifts the shadows, a haze,
//! `soft-light` colour casts for white balance and a radial vignette. [`Look::apply`] runs the
//! same arithmetic on one colour, which is what the histogram is computed with, so the two
//! always agree.

use super::data::Photo;
use super::edit::Edit;
use super::param::Param;

/// A `soft-light` overlay colour and how strongly it is laid over the photo.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Cast {
    pub rgb: [f64; 3],
    pub opacity: f64,
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Look {
    pub brightness: f64,
    pub contrast: f64,
    pub saturate: f64,
    pub hue: f64,
    pub sepia: f64,
    /// Noise reduction, as a blur radius in preview pixels.
    pub smooth: f64,
    /// The grey of the `screen` layer: screening grey `a` gives `v + a·(1 − v)`, which lifts
    /// dark tones more than light ones.
    pub lift: f64,
    /// A pale veil, for negative dehaze.
    pub haze: f64,
    pub warmth: Cast,
    pub tint: Cast,
    /// Negative darkens the corners, positive brightens them.
    pub vignette: f64,
    /// Where the vignette starts, as a percentage of the way to the corner.
    pub vignette_start: f64,
    pub grain: f64,
}

const WARM: [f64; 3] = [1.0, 0.62, 0.22];
const COOL: [f64; 3] = [0.24, 0.55, 1.0];
const MAGENTA: [f64; 3] = [0.9, 0.3, 0.85];
const GREEN: [f64; 3] = [0.35, 0.85, 0.35];

impl Look {
    pub fn of(edit: &Edit, photo: &Photo) -> Self {
        let v = |p: Param| edit.get(p) / 100.0;
        let curve = edit.curve;
        let mid = curve.at(0.5) / 0.5;
        let slope = (curve.at(0.75) - curve.at(0.25)) / 0.5;
        let ev = edit.get(Param::Exposure) + v(Param::Whites) * 0.35 + v(Param::Highlights) * 0.15;
        let dehaze = v(Param::Dehaze);
        let warm = (edit.get(Param::Temperature) - photo.kelvin) / 1000.0;
        let tint = (edit.get(Param::Tint) - photo.tint) / 150.0;
        Look {
            brightness: 2f64.powf(ev) * mid.powf(0.8) * curve.0[4],
            contrast: (1.0 + v(Param::Contrast) * 0.5)
                * (1.0 + v(Param::Clarity) * 0.22)
                * (1.0 + dehaze.max(0.0) * 0.35)
                * (1.0 - v(Param::Blacks) * 0.2)
                * (1.0 - v(Param::Shadows) * 0.1)
                * (1.0 + v(Param::Highlights) * 0.15)
                * slope,
            saturate: (1.0
                + v(Param::Saturation)
                + v(Param::Vibrance) * 0.6
                + dehaze.max(0.0) * 0.2)
                .max(0.0),
            hue: edit.get(Param::Hue),
            sepia: v(Param::Toning) * 0.85,
            smooth: v(Param::NoiseReduction) * 1.4,
            lift: v(Param::Shadows).max(0.0) * 0.22
                + v(Param::Blacks).max(0.0) * 0.12
                + curve.0[0] * 0.9,
            haze: (-dehaze).max(0.0) * 0.45,
            warmth: Cast {
                rgb: if warm >= 0.0 { WARM } else { COOL },
                opacity: (warm.abs() * 0.2).min(1.0),
            },
            tint: Cast {
                rgb: if tint >= 0.0 { MAGENTA } else { GREEN },
                opacity: (tint.abs() * 0.75).min(1.0),
            },
            vignette: v(Param::Vignette),
            vignette_start: 68.0 - edit.get(Param::Feather) * 0.5,
            grain: v(Param::Grain) * 0.45,
        }
    }

    /// The `filter` chain for the image. Thumbnails pass a smaller scale, so noise reduction
    /// blurs them as much as it blurs the preview, relative to their size.
    pub fn filter(&self, scale: f64) -> String {
        format!(
            "brightness({:.3}) contrast({:.3}) saturate({:.3}) hue-rotate({:.1}deg) sepia({:.3}) blur({:.2}px)",
            self.brightness,
            self.contrast,
            self.saturate,
            self.hue,
            self.sepia,
            self.smooth * scale
        )
    }

    pub fn vignette_image(&self) -> String {
        let ink = if self.vignette < 0.0 {
            "0 0 0"
        } else {
            "255 255 255"
        };
        let alpha = self.vignette.abs() * 0.85;
        format!(
            "radial-gradient(ellipse at center, rgb({ink} / 0) {:.1}%, rgb({ink} / {alpha:.3}) 100%)",
            self.vignette_start
        )
    }

    /// One colour through the whole look, in the order it is drawn. Each step clamps, as a
    /// filter step does.
    pub fn apply(&self, rgb: [f64; 3]) -> [f64; 3] {
        let clamp = |c: [f64; 3]| c.map(|v| v.clamp(0.0, 1.0));
        let mut c = clamp(rgb.map(|v| v * self.brightness));
        c = clamp(c.map(|v| (v - 0.5) * self.contrast + 0.5));
        c = clamp(matrix(&saturate(self.saturate), c));
        c = clamp(matrix(&hue_rotate(self.hue), c));
        let s = self.sepia;
        let toned = matrix(&SEPIA, c);
        c = clamp([0, 1, 2].map(|i| c[i] + (toned[i] - c[i]) * s));
        c = c.map(|v| 1.0 - (1.0 - v) * (1.0 - self.lift));
        c = c.map(|v| v + (0.88 - v) * self.haze);
        for cast in [self.warmth, self.tint] {
            c = [0, 1, 2].map(|i| c[i] + (soft_light(c[i], cast.rgb[i]) - c[i]) * cast.opacity);
        }
        // The vignette touches the corners only: count it as a quarter of its strength.
        let corner = self.vignette.abs() * 0.85 * 0.25;
        let ink = if self.vignette < 0.0 { 0.0 } else { 1.0 };
        clamp(c.map(|v| v + (ink - v) * corner))
    }
}

/// The `soft-light` blend of one channel, as the Compositing specification defines it:
/// `source` above one half lightens the `backdrop`, below one half darkens it.
fn soft_light(backdrop: f64, source: f64) -> f64 {
    let b = backdrop;
    if source <= 0.5 {
        b - (1.0 - 2.0 * source) * b * (1.0 - b)
    } else {
        let d = if b <= 0.25 {
            ((16.0 * b - 12.0) * b + 4.0) * b
        } else {
            b.sqrt()
        };
        b + (2.0 * source - 1.0) * (d - b)
    }
}

fn matrix(m: &[[f64; 3]; 3], c: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|r| m[r][0] * c[0] + m[r][1] * c[1] + m[r][2] * c[2])
}

/// The matrices the Filter Effects specification gives for `saturate()`, `hue-rotate()` and
/// `sepia()`.
fn saturate(s: f64) -> [[f64; 3]; 3] {
    [
        [0.213 + 0.787 * s, 0.715 - 0.715 * s, 0.072 - 0.072 * s],
        [0.213 - 0.213 * s, 0.715 + 0.285 * s, 0.072 - 0.072 * s],
        [0.213 - 0.213 * s, 0.715 - 0.715 * s, 0.072 + 0.928 * s],
    ]
}

fn hue_rotate(degrees: f64) -> [[f64; 3]; 3] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [
        [
            0.213 + cos * 0.787 - sin * 0.213,
            0.715 - cos * 0.715 - sin * 0.715,
            0.072 - cos * 0.072 + sin * 0.928,
        ],
        [
            0.213 - cos * 0.213 + sin * 0.143,
            0.715 + cos * 0.285 + sin * 0.140,
            0.072 - cos * 0.072 - sin * 0.283,
        ],
        [
            0.213 - cos * 0.213 - sin * 0.787,
            0.715 - cos * 0.715 + sin * 0.715,
            0.072 + cos * 0.928 + sin * 0.072,
        ],
    ]
}

const SEPIA: [[f64; 3]; 3] = [
    [0.393, 0.769, 0.189],
    [0.349, 0.686, 0.168],
    [0.272, 0.534, 0.131],
];

/// A colour for CSS, from components in `0..=1`.
pub fn css_rgb(rgb: [f64; 3]) -> String {
    let [r, g, b] = rgb.map(|v| (v * 255.0).round() as u8);
    format!("rgb({r} {g} {b})")
}
