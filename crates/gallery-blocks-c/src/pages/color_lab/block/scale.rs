//! The tint and shade scale: eleven steps from 50 to 950 around the colour being edited.

use super::color::{Oklch, Rgb, contrast};
use super::data::{LADDER, STEPS};
use super::paint::Paint;

/// One generated step.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Step {
    pub name: u16,
    pub paint: Paint,
    /// Whether this is the step the colour itself was placed at.
    pub base: bool,
    /// Whether white text reads better on it than black.
    pub light_text: bool,
}

/// Places the colour at the step nearest its OKLCH lightness and walks the ladder either
/// side of it. Hue stays put; each step keeps a share of the chroma, and any step sRGB cannot
/// show at that chroma is brought into gamut by reducing chroma alone.
pub fn generate(ok: Oklch, paint: Paint) -> Vec<Step> {
    let base = LADDER
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1.0 - ok.l).abs().total_cmp(&(b.1.0 - ok.l).abs()))
        .map_or(5, |(i, _)| i);
    let share = LADDER[base].1;
    LADDER
        .iter()
        .zip(STEPS)
        .enumerate()
        .map(|(i, (&(l, keep), name))| {
            let paint = if i == base {
                Paint {
                    alpha: 1.0,
                    ..paint
                }
            } else {
                let c = ok.c * keep / share;
                Paint::new(Oklch { l, c, h: ok.h }.to_rgb(), 1.0)
            };
            let rgb = paint.rgb();
            Step {
                name,
                paint,
                base: i == base,
                light_text: contrast(Rgb::WHITE, rgb) > contrast(Rgb::BLACK, rgb),
            }
        })
        .collect()
}
