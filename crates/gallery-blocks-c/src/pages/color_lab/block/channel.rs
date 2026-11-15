//! The ten channels a colour is edited through, in the units people read them in.

use super::color::{Hsv, MAX_CHROMA, Oklch, Rgb};
use super::paint::Paint;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Channel {
    Hue,
    Saturation,
    Value,
    Red,
    Green,
    Blue,
    Lightness,
    Chroma,
    OkHue,
    Alpha,
}

impl Channel {
    pub const HSV: [Channel; 3] = [Channel::Hue, Channel::Saturation, Channel::Value];
    pub const RGB: [Channel; 3] = [Channel::Red, Channel::Green, Channel::Blue];
    pub const OKLCH: [Channel; 3] = [Channel::Lightness, Channel::Chroma, Channel::OkHue];

    /// The letter beside the slider, which is also what is dragged to scrub.
    pub fn letter(self) -> &'static str {
        match self {
            Channel::Hue | Channel::OkHue => "H",
            Channel::Saturation => "S",
            Channel::Value => "V",
            Channel::Red => "R",
            Channel::Green => "G",
            Channel::Blue => "B",
            Channel::Lightness => "L",
            Channel::Chroma => "C",
            Channel::Alpha => "A",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Channel::Hue => "Hue",
            Channel::Saturation => "Saturation",
            Channel::Value => "Brightness",
            Channel::Red => "Red",
            Channel::Green => "Green",
            Channel::Blue => "Blue",
            Channel::Lightness => "Lightness",
            Channel::Chroma => "Chroma",
            Channel::OkHue => "OKLCH hue",
            Channel::Alpha => "Opacity",
        }
    }

    /// The range, in display units.
    pub fn max(self) -> f64 {
        match self {
            Channel::Hue | Channel::OkHue => 360.0,
            Channel::Red | Channel::Green | Channel::Blue => 255.0,
            Channel::Chroma => MAX_CHROMA,
            _ => 100.0,
        }
    }

    pub fn decimals(self) -> usize {
        match self {
            Channel::Chroma => 3,
            Channel::Lightness | Channel::OkHue => 1,
            _ => 0,
        }
    }

    /// One arrow-key step.
    pub fn step(self) -> f64 {
        match self {
            Channel::Chroma => 0.002,
            _ => 1.0,
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Channel::Hue | Channel::OkHue => "°",
            Channel::Red | Channel::Green | Channel::Blue | Channel::Chroma => "",
            _ => "%",
        }
    }

    /// The value as it reads, given the paint and its OKLCH.
    pub fn read(self, paint: Paint, ok: Oklch) -> f64 {
        let rgb = paint.rgb();
        match self {
            Channel::Hue => paint.hsv.h,
            Channel::Saturation => paint.hsv.s * 100.0,
            Channel::Value => paint.hsv.v * 100.0,
            Channel::Red => rgb.r * 255.0,
            Channel::Green => rgb.g * 255.0,
            Channel::Blue => rgb.b * 255.0,
            Channel::Lightness => ok.l * 100.0,
            Channel::Chroma => ok.c,
            Channel::OkHue => ok.h,
            Channel::Alpha => paint.alpha * 100.0,
        }
    }

    pub fn format(self, value: f64) -> String {
        format!("{value:.0$}", self.decimals())
    }

    /// What the track shows: the colour the channel makes at evenly spaced positions.
    pub fn stops(self, paint: Paint, ok: Oklch) -> Vec<Paint> {
        let hsv = paint.hsv;
        let solid = |rgb: Rgb| Paint::new(rgb, 1.0);
        let from_hsv = |h: f64, s: f64, v: f64| solid(Hsv { h, s, v }.to_rgb());
        let along = |n: usize, f: &dyn Fn(f64) -> Paint| {
            (0..=n).map(|i| f(i as f64 / n as f64)).collect::<Vec<_>>()
        };
        let rgb = paint.rgb();
        match self {
            Channel::Hue => along(6, &|t| from_hsv(t * 360.0, 1.0, 1.0)),
            Channel::Saturation => along(1, &|t| from_hsv(hsv.h, t, hsv.v)),
            Channel::Value => along(1, &|t| from_hsv(hsv.h, hsv.s, t)),
            Channel::Red => along(1, &|t| solid(Rgb { r: t, ..rgb })),
            Channel::Green => along(1, &|t| solid(Rgb { g: t, ..rgb })),
            Channel::Blue => along(1, &|t| solid(Rgb { b: t, ..rgb })),
            Channel::Lightness => along(10, &|t| solid(Oklch { l: t, ..ok }.to_rgb())),
            Channel::Chroma => along(10, &|t| {
                solid(
                    Oklch {
                        c: t * MAX_CHROMA,
                        ..ok
                    }
                    .to_rgb(),
                )
            }),
            Channel::OkHue => along(12, &|t| solid(Oklch { h: t * 360.0, ..ok }.to_rgb())),
            Channel::Alpha => along(1, &|t| Paint { alpha: t, ..paint }),
        }
    }
}

/// A left-to-right gradient through the stops, for `background-image`.
pub fn gradient(stops: &[Paint]) -> String {
    let last = (stops.len().max(2) - 1) as f64;
    let parts: Vec<String> = stops
        .iter()
        .enumerate()
        .map(|(i, p)| format!("{} {:.1}%", p.css(), i as f64 / last * 100.0))
        .collect();
    format!("linear-gradient(to right, {})", parts.join(", "))
}
