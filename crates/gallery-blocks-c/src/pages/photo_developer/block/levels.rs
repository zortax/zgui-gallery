//! The histogram's numbers. A photo's tones are described by three humps (see
//! [`Tone`](super::data::Tone)); each is sampled into colours, every colour goes through the
//! [`Look`], and where it lands is counted per channel. Nothing reads pixels, yet the shape
//! moves exactly as the look says it should.

use super::data::Photo;
use super::look::Look;

pub const BINS: usize = 96;

#[derive(Clone, PartialEq, Debug)]
pub struct Levels {
    /// Red, green and blue, each scaled so the tallest bin away from the ends is 1.
    pub channels: [[f32; BINS]; 3],
    /// Whether enough of the frame is pure black or pure white to warn about.
    pub clips_shadows: bool,
    pub clips_highlights: bool,
}

pub fn levels(photo: &Photo, look: &Look) -> Levels {
    const SAMPLES: usize = 220;
    let mut channels = [[0f32; BINS]; 3];
    let (mut low, mut high, mut total) = (0.0, 0.0, 0.0);
    for i in 0..SAMPLES {
        let v = (i as f64 + 0.5) / SAMPLES as f64;
        let weight: f64 = photo
            .tones
            .iter()
            .map(|t| {
                let spread = t.spread.max(0.03);
                t.weight / spread * (-0.5 * ((v - t.at) / spread).powi(2)).exp()
            })
            .sum();
        // Each tone appears in a few colours around its average cast.
        for (k, share) in [(-1.0, 0.25), (0.0, 0.5), (1.0, 0.25)] {
            let rgb = [0, 1, 2].map(|c| (v + photo.cast[c] * (1.0 + 0.9 * k)).clamp(0.0, 1.0));
            let out = look.apply(rgb);
            let w = weight * share;
            for (c, value) in out.into_iter().enumerate() {
                deposit(&mut channels[c], value, w as f32);
                total += w;
                if value <= 0.004 {
                    low += w;
                }
                if value >= 0.996 {
                    high += w;
                }
            }
        }
    }
    for channel in &mut channels {
        *channel = smooth(channel);
    }
    let peak = channels
        .iter()
        .flat_map(|c| c[2..BINS - 2].iter().copied())
        .fold(1e-6, f32::max);
    for channel in &mut channels {
        for bin in channel.iter_mut() {
            *bin = (*bin / (peak * 1.08)).min(1.0);
        }
    }
    Levels {
        channels,
        clips_shadows: low / total > 0.01,
        clips_highlights: high / total > 0.01,
    }
}

/// Splits one sample between the two bins it falls between.
fn deposit(bins: &mut [f32; BINS], value: f64, weight: f32) {
    let at = value.clamp(0.0, 1.0) * (BINS - 1) as f64;
    let i = at.floor() as usize;
    let f = (at - i as f64) as f32;
    bins[i] += weight * (1.0 - f);
    if i + 1 < BINS {
        bins[i + 1] += weight * f;
    }
}

fn smooth(bins: &[f32; BINS]) -> [f32; BINS] {
    const KERNEL: [f32; 5] = [1.0, 3.0, 4.0, 3.0, 1.0];
    let mut out = [0f32; BINS];
    for (i, slot) in out.iter_mut().enumerate() {
        let (mut sum, mut norm) = (0.0, 0.0);
        for (k, w) in KERNEL.iter().enumerate() {
            let j = i as isize + k as isize - 2;
            if (0..BINS as isize).contains(&j) {
                sum += bins[j as usize] * w;
                norm += w;
            }
        }
        *slot = sum / norm;
    }
    out
}
