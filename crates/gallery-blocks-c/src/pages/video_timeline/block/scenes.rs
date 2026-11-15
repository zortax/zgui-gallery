//! The three moving pictures the test patterns are made of, worked out for one point of the
//! 1920 × 1080 frame at source frame `t`.

use super::looks::{HEIGHT, WIDTH};
use super::media::Media;

pub type Rgb = [f32; 3];

/// Sky over sea, a sun crossing slowly and waves rolling in.
pub fn horizon(m: &Media, t: f32, u: f32, v: f32) -> Rgb {
    let (sky, glow, sea) = (m.rgb(0), m.rgb(1), m.rgb(2));
    let line = 640.0 + 6.0 * (t * 0.02).sin();
    let sun = (260.0 + (t * 1.6) % 1400.0, 380.0 + 30.0 * (t * 0.011).sin());
    let to_sun = ((u - sun.0).powi(2) + (v - sun.1).powi(2)).sqrt();
    if v < line {
        let base = mix(sky, glow, (v / line).powf(1.6));
        if to_sun < 64.0 {
            return mix(glow, [1.0, 0.97, 0.88], 0.75);
        }
        mix(base, glow, (1.0 - to_sun / 300.0).max(0.0) * 0.5)
    } else {
        let depth = (v - line) / (HEIGHT - line);
        let wave = 0.5 + 0.5 * (u * 0.018 + t * 0.12 + depth * 40.0).sin();
        let shimmer = if (u - sun.0).abs() < 60.0 * (1.0 - depth) && wave > 0.6 {
            0.45
        } else {
            0.0
        };
        let water = mix(mix(glow, sea, 0.55 + 0.45 * depth), sea, wave * 0.35);
        mix(water, [1.0, 0.95, 0.85], shimmer)
    }
}

/// SMPTE-style colour bars with a ring sweeping over them.
pub fn bars(t: f32, u: f32, v: f32) -> Rgb {
    const TOP: [Rgb; 7] = [
        [0.75, 0.75, 0.75],
        [0.75, 0.75, 0.0],
        [0.0, 0.75, 0.75],
        [0.0, 0.75, 0.0],
        [0.75, 0.0, 0.75],
        [0.75, 0.0, 0.0],
        [0.0, 0.0, 0.75],
    ];
    const MIDDLE: [Rgb; 7] = [
        [0.0, 0.0, 0.75],
        [0.07, 0.07, 0.07],
        [0.75, 0.0, 0.75],
        [0.07, 0.07, 0.07],
        [0.0, 0.75, 0.75],
        [0.07, 0.07, 0.07],
        [0.75, 0.75, 0.75],
    ];
    let column = ((u / WIDTH * 7.0) as usize).min(6);
    let base = if v < 720.0 {
        TOP[column]
    } else if v < 810.0 {
        MIDDLE[column]
    } else {
        match (u / WIDTH * 28.0) as usize {
            0..=4 => [0.0, 0.13, 0.3],
            5..=9 => [1.0, 1.0, 1.0],
            10..=14 => [0.2, 0.0, 0.42],
            20 => [0.03, 0.03, 0.03],
            22 => [0.11, 0.11, 0.11],
            _ => [0.07, 0.07, 0.07],
        }
    };
    let centre = (
        960.0 + 640.0 * (t * 0.031).sin(),
        400.0 + 200.0 * (t * 0.047).sin(),
    );
    let d = ((u - centre.0).powi(2) + (v - centre.1).powi(2)).sqrt();
    let ring = (1.0 - ((d - 150.0).abs() / 9.0)).clamp(0.0, 1.0);
    mix(base, [1.0; 3], ring * 0.9)
}

/// Rings spreading from a drifting centre, under a turning square.
pub fn rings(m: &Media, t: f32, u: f32, v: f32) -> Rgb {
    let (back, ring, shade) = (m.rgb(0), m.rgb(1), m.rgb(2));
    let centre = (
        760.0 + 220.0 * (t * 0.02).cos(),
        520.0 + 140.0 * (t * 0.027).sin(),
    );
    let d = ((u - centre.0).powi(2) + (v - centre.1).powi(2)).sqrt();
    let band = 0.5 + 0.5 * (d * 0.05 - t * 0.3).sin();
    let vignette = (((u - 960.0) / 1100.0).powi(2) + ((v - 540.0) / 700.0).powi(2)).min(1.0);
    let mut rgb = mix(mix(back, ring, band * 0.8), shade, vignette * 0.7);
    // The square, turned about its own centre.
    let (cx, cy, half) = (1480.0, 320.0, 120.0);
    let angle = t * 0.035;
    let (s, c) = angle.sin_cos();
    let (dx, dy) = (u - cx, v - cy);
    let (rx, ry) = (c * dx + s * dy, -s * dx + c * dy);
    if rx.abs() < half && ry.abs() < half {
        rgb = mix(rgb, shade, 0.85);
    }
    rgb
}

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
