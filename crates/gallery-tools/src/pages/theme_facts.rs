//! What a theme's CSS says about its shape: corners, density, type and motion, read out of the
//! declarations rather than kept in a second table that could drift from them.

use gallery_kit::theme::{GalleryTheme, Schemes, declared_value};

/// The shape of a theme, as its light declarations state it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Facts {
    /// `--zui-radius-base`, in pixels.
    pub radius: f64,
    /// `--zui-space-base`, in pixels.
    pub space: f64,
    /// The first family of `--zui-type-family-sans`.
    pub sans: String,
    /// The first family of `--gallery-font-heading`, or the sans family.
    pub heading: String,
    /// The family zgui-terminal is configured with.
    pub mono: String,
    /// `--zui-type-size-sm`, in pixels: the size of body text in controls.
    pub text: f64,
    /// `--zui-motion-duration-normal`, in milliseconds.
    pub duration: f64,
}

impl Facts {
    /// Reads the facts of `theme`.
    pub(crate) fn of(theme: &GalleryTheme) -> Self {
        let css = theme.dark_css();
        let read = |name: &str| declared_value(css, name);
        let sans = read("--zui-type-family-sans").map_or_else(|| "Geist".to_owned(), first_family);
        Self {
            radius: read("--zui-radius-base").and_then(pixels).unwrap_or(10.0),
            space: read("--zui-space-base").and_then(pixels).unwrap_or(4.0),
            heading: read("--gallery-font-heading").map_or_else(|| sans.clone(), first_family),
            sans,
            mono: theme.mono_font.to_owned(),
            text: read("--zui-type-size-sm").and_then(pixels).unwrap_or(14.0),
            duration: read("--zui-motion-duration-normal")
                .and_then(millis)
                .unwrap_or(150.0),
        }
    }

    /// One line that says how the theme differs from the stock look.
    pub(crate) fn summary(&self, theme: &GalleryTheme) -> String {
        let mut parts = vec![
            format!("{}px corners", trim(self.radius)),
            format!("{}px step", trim(self.space)),
        ];
        if (self.text - 14.0).abs() > 0.1 {
            parts.push(format!("{}px text", trim(self.text)));
        }
        let fonts = if self.heading == self.sans {
            format!("{} / {}", self.sans, self.mono)
        } else {
            format!("{} + {} / {}", self.sans, self.heading, self.mono)
        };
        parts.push(fonts);
        parts.push(if self.duration <= 1.0 {
            "no motion".to_owned()
        } else {
            format!("{}ms motion", trim(self.duration))
        });
        if theme.schemes == Schemes::DarkOnly {
            parts.push("dark only".to_owned());
        }
        parts.join(" · ")
    }
}

/// The first family of a `font-family` list, without its quotes.
pub(crate) fn first_family(list: &str) -> String {
    list.split(',')
        .next()
        .unwrap_or(list)
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_owned()
}

/// A `px` length as a number.
pub(crate) fn pixels(value: &str) -> Option<f64> {
    value.trim().strip_suffix("px")?.trim().parse().ok()
}

/// A `ms` or `s` duration as milliseconds.
pub(crate) fn millis(value: &str) -> Option<f64> {
    let value = value.trim();
    if let Some(ms) = value.strip_suffix("ms") {
        return ms.trim().parse().ok();
    }
    value
        .strip_suffix('s')?
        .trim()
        .parse::<f64>()
        .ok()
        .map(|s| s * 1000.0)
}

/// A number without a trailing `.0`.
pub(crate) fn trim(value: f64) -> String {
    if (value - value.round()).abs() < 0.001 {
        format!("{}", value.round() as i64)
    } else {
        format!("{value:.1}")
    }
}

/// An sRGB hex colour or an `oklch()` colour as `(lightness, chroma, hue)`.
pub(crate) fn oklch_of(value: &str) -> Option<(f64, f64, f64)> {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#') {
        let hex = hex.get(..6)?;
        let channel = |at: usize| {
            u8::from_str_radix(&hex[at..at + 2], 16)
                .ok()
                .map(|c| f64::from(c) / 255.0)
        };
        return Some(srgb_to_oklch(channel(0)?, channel(2)?, channel(4)?));
    }
    let inner = value.strip_prefix("oklch(")?.strip_suffix(')')?;
    let inner = inner.split('/').next()?;
    let mut parts = inner.split_whitespace();
    let l = parts.next()?;
    let l = match l.strip_suffix('%') {
        Some(percent) => percent.parse::<f64>().ok()? / 100.0,
        None => l.parse().ok()?,
    };
    let c = parts.next()?.parse().ok()?;
    let h = parts.next().and_then(|h| h.parse().ok()).unwrap_or(0.0);
    Some((l, c, h))
}

/// Björn Ottosson's OKLab, in its cylindrical form.
fn srgb_to_oklch(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let linear = |c: f64| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (linear(r), linear(g), linear(b));
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    let ok_l = 0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s;
    let ok_a = 1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s;
    let ok_b = 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s;
    let chroma = (ok_a * ok_a + ok_b * ok_b).sqrt();
    let hue = ok_b.atan2(ok_a).to_degrees().rem_euclid(360.0);
    (ok_l, chroma, hue)
}

#[cfg(test)]
mod tests {
    use super::{first_family, millis, oklch_of, pixels};

    #[test]
    fn reads_lengths_durations_and_families() {
        assert_eq!(pixels("12px"), Some(12.0));
        assert_eq!(millis("200ms"), Some(200.0));
        assert_eq!(millis("0.3s"), Some(300.0));
        assert_eq!(first_family("\"Inter\", Geist, sans-serif"), "Inter");
    }

    #[test]
    fn converts_hex_and_reads_oklch() {
        let (l, c, _) = oklch_of("#ffffff").unwrap();
        assert!((l - 1.0).abs() < 0.001 && c < 0.001);
        assert_eq!(oklch_of("oklch(0.55 0.11 250)"), Some((0.55, 0.11, 250.0)));
        let (_, _, h) = oklch_of("#ff0000").unwrap();
        assert!((h - 29.2).abs() < 1.0, "red sits near 29 degrees, got {h}");
    }
}
