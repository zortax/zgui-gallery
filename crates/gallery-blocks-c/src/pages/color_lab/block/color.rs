//! Colour models and the conversions between them. Plain `f64` maths, no UI.

/// A colour in gamma-encoded sRGB, each channel from 0 to 1.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Rgb {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

/// Hue in degrees, saturation and value from 0 to 1.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Hsv {
    pub h: f64,
    pub s: f64,
    pub v: f64,
}

/// OKLCH: perceptual lightness from 0 to 1, chroma from 0 to about 0.37, hue in degrees.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

/// The largest chroma the OKLCH sliders reach. sRGB tops out near 0.32.
pub const MAX_CHROMA: f64 = 0.37;

impl Rgb {
    pub const WHITE: Rgb = Rgb::new(1.0, 1.0, 1.0);
    pub const BLACK: Rgb = Rgb::new(0.0, 0.0, 0.0);

    pub const fn new(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b }
    }

    /// From a `0xRRGGBB` literal.
    pub const fn hex(value: u32) -> Self {
        Self::new(
            ((value >> 16) & 0xff) as f64 / 255.0,
            ((value >> 8) & 0xff) as f64 / 255.0,
            (value & 0xff) as f64 / 255.0,
        )
    }

    pub fn bytes(self) -> [u8; 3] {
        let byte = |c: f64| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
        [byte(self.r), byte(self.g), byte(self.b)]
    }

    /// Whether every channel is inside 0..=1, allowing for rounding.
    pub fn in_gamut(self) -> bool {
        let ok = |c: f64| (-1e-4..=1.0 + 1e-4).contains(&c);
        ok(self.r) && ok(self.g) && ok(self.b)
    }

    pub fn clamped(self) -> Self {
        Self::new(
            self.r.clamp(0.0, 1.0),
            self.g.clamp(0.0, 1.0),
            self.b.clamp(0.0, 1.0),
        )
    }

    /// `self` at `alpha` laid over an opaque `under`.
    pub fn over(self, alpha: f64, under: Rgb) -> Self {
        let mix = |a: f64, b: f64| a * alpha + b * (1.0 - alpha);
        Self::new(
            mix(self.r, under.r),
            mix(self.g, under.g),
            mix(self.b, under.b),
        )
    }

    /// WCAG 2 relative luminance.
    pub fn luminance(self) -> f64 {
        let [r, g, b] = self.linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    fn linear(self) -> [f64; 3] {
        let f = |c: f64| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        [f(self.r), f(self.g), f(self.b)]
    }

    pub(super) fn from_linear(r: f64, g: f64, b: f64) -> Self {
        let f = |c: f64| {
            if c <= 0.003_130_8 {
                c * 12.92
            } else {
                1.055 * c.signum() * c.abs().powf(1.0 / 2.4) - 0.055
            }
        };
        Self::new(f(r), f(g), f(b))
    }

    /// OKLab as `[l, a, b]`.
    pub fn oklab(self) -> [f64; 3] {
        let [r, g, b] = self.linear();
        let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
        let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
        let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
        [
            0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
            1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
            0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
        ]
    }

    pub fn to_oklch(self) -> Oklch {
        let [l, a, b] = self.oklab();
        let c = a.hypot(b);
        let h = b.atan2(a).to_degrees().rem_euclid(360.0);
        Oklch { l, c, h }
    }

    /// The perceptual distance to another colour, scaled so 1.0 is a just-noticeable step.
    pub fn delta_e(self, other: Rgb) -> f64 {
        let ([l1, a1, b1], [l2, a2, b2]) = (self.oklab(), other.oklab());
        ((l1 - l2).powi(2) + (a1 - a2).powi(2) + (b1 - b2).powi(2)).sqrt() * 100.0
    }
}

/// The WCAG contrast ratio between two opaque colours, from 1 to 21.
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (a.luminance(), b.luminance());
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}
