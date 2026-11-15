//! Converting HSV and OKLCH to and from sRGB, and fitting OKLCH into sRGB.

use super::color::{Hsv, MAX_CHROMA, Oklch, Rgb};

impl Hsv {
    pub fn to_rgb(self) -> Rgb {
        let h = self.h.rem_euclid(360.0) / 60.0;
        let c = self.v * self.s;
        let x = c * (1.0 - (h % 2.0 - 1.0).abs());
        let (r, g, b) = match h as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = self.v - c;
        Rgb::new(r + m, g + m, b + m)
    }

    /// The HSV of `rgb`. Grey has no hue and black no saturation, so those come from `keep`.
    pub fn from_rgb(rgb: Rgb, keep: Hsv) -> Self {
        let Rgb { r, g, b } = rgb.clamped();
        let max = r.max(g).max(b);
        let delta = max - r.min(g).min(b);
        let h = if delta < 1e-9 {
            keep.h
        } else if max == r {
            60.0 * ((g - b) / delta).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };
        let s = if max < 1e-9 { keep.s } else { delta / max };
        Self { h, s, v: max }
    }
}

impl Oklch {
    /// The colour, which may fall outside sRGB.
    pub fn to_rgb_unclamped(self) -> Rgb {
        let (a, b) = (
            self.c * self.h.to_radians().cos(),
            self.c * self.h.to_radians().sin(),
        );
        let l = (self.l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
        let m = (self.l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
        let s = (self.l - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
        Rgb::from_linear(
            4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
            -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
            -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s,
        )
    }

    /// The most chroma this lightness and hue keep inside sRGB.
    pub fn max_chroma(self) -> f64 {
        let (mut low, mut high) = (0.0, MAX_CHROMA);
        for _ in 0..24 {
            let mid = (low + high) / 2.0;
            if (Oklch { c: mid, ..self }).to_rgb_unclamped().in_gamut() {
                low = mid;
            } else {
                high = mid;
            }
        }
        low
    }

    /// The colour inside sRGB: chroma is reduced until it fits, lightness and hue are kept.
    pub fn to_rgb(self) -> Rgb {
        let fits = Oklch {
            c: self.c.min(self.max_chroma()),
            ..self
        };
        fits.to_rgb_unclamped().clamped()
    }
}
