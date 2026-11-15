//! What the builder's controls hold, and the declarations they turn into.
//!
//! Every setting starts at what the active theme says. Only the settings that differ from that
//! starting point are written out, so an untouched builder overrides nothing and a touched one
//! overrides exactly what was moved.

use std::fmt::Write as _;

use gallery_kit::theme::{GalleryTheme, Overrides, declared_value};

use crate::pages::theme_facts::{Facts, millis, oklch_of, trim};

/// The families a control can choose from: every vendored family.
pub(super) const SANS_FAMILIES: &[&str] = &[
    "Geist",
    "Inter",
    "Space Grotesk",
    "Nunito",
    "Newsreader",
    "VT323",
    "JetBrains Mono",
    "Geist Mono",
];
/// The families the monospace control can choose from.
pub(super) const MONO_FAMILIES: &[&str] = &["Geist Mono", "JetBrains Mono", "VT323"];

/// The border styles, as the values of the border toggle group.
pub(super) const BORDERS: &[(&str, &str)] = &[
    ("0", "None"),
    ("1", "Hairline"),
    ("2", "Bold"),
    ("3", "Heavy"),
];

/// Everything the controls hold.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Settings {
    /// The primary colour's hue, in degrees.
    pub hue: f64,
    /// The primary colour's chroma.
    pub chroma: f64,
    /// Whether the neutrals are regenerated from a tint.
    pub tint: bool,
    /// The neutrals' hue, in degrees.
    pub tint_hue: f64,
    /// The neutrals' chroma.
    pub tint_amount: f64,
    /// `--zui-radius-base`, in pixels.
    pub radius: f64,
    /// `--zui-space-base`, in pixels.
    pub space: f64,
    /// How strong shadows are, where one is the theme's own.
    pub shadow: f64,
    /// How long motion takes, where one is the theme's own and nought is instant.
    pub motion: f64,
    /// The body family.
    pub sans: String,
    /// The heading family.
    pub heading: String,
    /// The monospace family.
    pub mono: String,
    /// The border width, one of [`BORDERS`].
    pub border: String,
}

impl Settings {
    /// The settings `theme` itself stands at.
    pub(super) fn of(theme: &GalleryTheme) -> Self {
        let facts = Facts::of(theme);
        let (_, chroma, hue) = declared_value(theme.dark_css(), "--zui-color-primary")
            .and_then(oklch_of)
            .unwrap_or((0.6, 0.0, 250.0));
        let (_, tint_amount, tint_hue) = declared_value(theme.dark_css(), "--zui-color-background")
            .and_then(oklch_of)
            .unwrap_or((0.15, 0.0, 250.0));
        Self {
            hue: hue.round(),
            chroma: (chroma * 200.0).round() / 200.0,
            tint: false,
            tint_hue: tint_hue.round(),
            tint_amount: (tint_amount.min(0.04) * 500.0).round() / 500.0,
            radius: facts.radius,
            space: facts.space,
            shadow: 1.0,
            motion: 1.0,
            sans: facts.sans,
            heading: facts.heading,
            mono: facts.mono,
            border: "1".to_owned(),
        }
    }

    /// How many groups differ from `base`.
    pub(super) fn changes(&self, base: &Self) -> usize {
        [
            self.hue != base.hue || self.chroma != base.chroma,
            self.tint,
            self.radius != base.radius,
            self.space != base.space,
            self.shadow != base.shadow,
            self.motion != base.motion,
            self.sans != base.sans || self.heading != base.heading || self.mono != base.mono,
            self.border != base.border,
        ]
        .into_iter()
        .filter(|changed| *changed)
        .count()
    }

    /// The declarations that lay these settings over `theme`.
    pub(super) fn overrides(&self, theme: &GalleryTheme, base: &Self) -> Overrides {
        let mut both = String::new();
        let mut light = String::new();
        let mut dark = String::new();

        if self.hue != base.hue || self.chroma != base.chroma {
            primary(&mut light, theme.light_css(), self.hue, self.chroma, false);
            primary(&mut dark, theme.dark_css(), self.hue, self.chroma, true);
        }
        if self.tint {
            neutrals(&mut light, self.tint_hue, self.tint_amount, false);
            neutrals(&mut dark, self.tint_hue, self.tint_amount, true);
        }
        if self.radius != base.radius {
            let _ = writeln!(both, "--zui-radius-base: {}px;", trim(self.radius));
        }
        if self.space != base.space {
            let _ = writeln!(both, "--zui-space-base: {}px;", trim(self.space));
        }
        if self.shadow != base.shadow {
            shadows(&mut light, self.shadow, false);
            shadows(&mut dark, self.shadow, true);
        }
        if self.motion != base.motion {
            motion(&mut both, theme.dark_css(), self.motion);
        }
        if self.sans != base.sans {
            let _ = writeln!(both, "--zui-type-family-sans: {};", family(&self.sans));
        }
        if self.heading != base.heading {
            let _ = writeln!(both, "--gallery-font-heading: {};", family(&self.heading));
        }
        if self.mono != base.mono {
            let _ = writeln!(
                both,
                "--zui-type-family-mono: \"{}\", monospace;",
                self.mono
            );
        }
        if self.border != base.border {
            let _ = writeln!(
                both,
                "--zui-surface-border: {}px solid var(--zui-color-border);",
                self.border
            );
        }
        Overrides { both, light, dark }
    }

    /// The component rules the border setting needs, which no token can say.
    pub(super) fn rules(&self, base: &Self) -> String {
        if self.border == base.border {
            return String::new();
        }
        let panels = ".zui-card.zui-card,\n.zui-alert.zui-alert,\n.zui-tabs__list.zui-tabs__list";
        let controls = "field.zui-field.zui-field,\neditor.zui-field.zui-field,\n.zui-select.zui-select,\n\
                        .zui-native-select.zui-native-select,\n.zui-checkbox.zui-checkbox,\n\
                        .zui-radio-group__item.zui-radio-group__item,\n\
                        .zui-button.zui-button[data-variant=\"outline\"],\n\
                        .zui-toggle.zui-toggle[data-variant=\"outline\"],\n\
                        .zui-badge.zui-badge[data-variant=\"outline\"]";
        match self.border.as_str() {
            "0" => format!("{panels} {{\n    border-width: 0;\n}}\n"),
            width => format!("{panels},\n{controls} {{\n    border-width: {width}px;\n}}\n"),
        }
    }
}

/// A `font-family` value for `name`, with a fallback of the same kind.
fn family(name: &str) -> String {
    let fallback = match name {
        "Newsreader" => "Georgia, serif",
        "VT323" | "JetBrains Mono" | "Geist Mono" => "monospace",
        _ => "sans-serif",
    };
    format!("\"{name}\", {fallback}")
}

/// The primary colour and the tokens that follow it, keeping each scheme's own lightness.
fn primary(out: &mut String, css: &str, hue: f64, chroma: f64, dark: bool) {
    let lightness = declared_value(css, "--zui-color-primary")
        .and_then(oklch_of)
        .map_or(if dark { 0.72 } else { 0.55 }, |(l, _, _)| {
            l.clamp(0.35, 0.85)
        });
    let ink = if lightness > 0.66 {
        format!("oklch(0.2 {:.3} {hue:.0})", chroma.min(0.04))
    } else {
        format!("oklch(0.985 {:.3} {hue:.0})", chroma.min(0.01))
    };
    let colour = format!("oklch({lightness:.3} {chroma:.3} {hue:.0})");
    let ring = format!(
        "oklch({:.3} {:.3} {hue:.0})",
        if dark { 0.68 } else { 0.62 },
        chroma * 0.9
    );
    for (name, value) in [
        ("primary", colour.as_str()),
        ("primary-foreground", ink.as_str()),
        ("ring", ring.as_str()),
        ("sidebar-primary", colour.as_str()),
        ("sidebar-primary-foreground", ink.as_str()),
        ("sidebar-ring", ring.as_str()),
        ("chart-1", colour.as_str()),
    ] {
        let _ = writeln!(out, "--zui-color-{name}: {value};");
    }
}

/// Every neutral surface, line and text colour, regenerated from one tint.
fn neutrals(out: &mut String, hue: f64, amount: f64, dark: bool) {
    let c = |factor: f64| amount * factor;
    let steps: &[(&str, f64, f64)] = if dark {
        &[
            ("background", 0.17, 1.0),
            ("foreground", 0.95, 0.3),
            ("card", 0.205, 1.0),
            ("card-foreground", 0.95, 0.3),
            ("popover", 0.225, 1.0),
            ("popover-foreground", 0.95, 0.3),
            ("secondary", 0.27, 1.0),
            ("secondary-foreground", 0.95, 0.3),
            ("muted", 0.25, 1.0),
            ("muted-foreground", 0.71, 0.8),
            ("accent", 0.28, 1.2),
            ("accent-foreground", 0.97, 0.3),
            ("border", 0.3, 1.0),
            ("input", 0.35, 1.0),
            ("sidebar", 0.15, 1.0),
            ("sidebar-foreground", 0.92, 0.3),
            ("sidebar-accent", 0.25, 1.2),
            ("sidebar-accent-foreground", 0.97, 0.3),
            ("sidebar-border", 0.26, 1.0),
        ]
    } else {
        &[
            ("background", 0.985, 0.4),
            ("foreground", 0.2, 1.0),
            ("card", 0.995, 0.2),
            ("card-foreground", 0.2, 1.0),
            ("popover", 0.995, 0.2),
            ("popover-foreground", 0.2, 1.0),
            ("secondary", 0.955, 1.0),
            ("secondary-foreground", 0.24, 1.0),
            ("muted", 0.955, 1.0),
            ("muted-foreground", 0.5, 1.2),
            ("accent", 0.94, 1.2),
            ("accent-foreground", 0.22, 1.0),
            ("border", 0.9, 1.0),
            ("input", 0.87, 1.0),
            ("sidebar", 0.965, 1.0),
            ("sidebar-foreground", 0.22, 1.0),
            ("sidebar-accent", 0.93, 1.2),
            ("sidebar-accent-foreground", 0.22, 1.0),
            ("sidebar-border", 0.9, 1.0),
        ]
    };
    for (name, lightness, factor) in steps {
        let _ = writeln!(
            out,
            "--zui-color-{name}: oklch({lightness:.3} {:.3} {hue:.0});",
            c(*factor)
        );
    }
}

/// The five shadow steps, at `strength` times their usual weight.
fn shadows(out: &mut String, strength: f64, dark: bool) {
    let base = if dark { 0.45 } else { 0.1 };
    let alpha = |factor: f64| format!("{:.0}%", (base * factor * strength * 100.0).min(100.0));
    let steps = [
        ("xs", format!("0 1px 2px 0 oklch(0 0 0 / {})", alpha(0.6))),
        (
            "sm",
            format!(
                "0 1px 3px 0 oklch(0 0 0 / {}), 0 1px 2px -1px oklch(0 0 0 / {})",
                alpha(1.0),
                alpha(1.0)
            ),
        ),
        (
            "md",
            format!("0 6px 16px -4px oklch(0 0 0 / {})", alpha(1.4)),
        ),
        (
            "lg",
            format!("0 14px 32px -8px oklch(0 0 0 / {})", alpha(1.7)),
        ),
        (
            "xl",
            format!("0 24px 48px -12px oklch(0 0 0 / {})", alpha(2.0)),
        ),
    ];
    for (name, value) in steps {
        let value = if strength <= 0.0 {
            "none".to_owned()
        } else {
            value
        };
        let _ = writeln!(out, "--zui-shadow-{name}: {value};");
    }
}

/// Every duration, scaled by `factor` from what `css` declares or the stock values.
fn motion(out: &mut String, css: &str, factor: f64) {
    let steps = [
        ("--zui-motion-duration-fast", 100.0),
        ("--zui-motion-duration-normal", 150.0),
        ("--zui-motion-duration-slow", 200.0),
        ("--zui-motion-duration-slower", 300.0),
        ("--zui-motion-duration-slowest", 500.0),
        ("--zui-surface-enter-duration", 150.0),
    ];
    for (name, stock) in steps {
        let declared = declared_value(css, name).and_then(millis).unwrap_or(stock);
        // One millisecond rather than none: a surface with a zero-length entrance never receives
        // its keyframes' end state, and a dialog is placed by that end state.
        let _ = writeln!(out, "{name}: {}ms;", (declared * factor).round().max(1.0));
    }
}

/// `css`'s `--zui-*` declarations with `extra` laid over them, as one block for a theme file.
pub(super) fn export(css: &str, extra: &[&str]) -> String {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for block in std::iter::once(css).chain(extra.iter().copied()) {
        for (name, value) in declarations(block) {
            if !name.starts_with("--zui-")
                || name.starts_with("--zui-surface-")
                || name == "--zui-scrim-blur"
            {
                continue;
            }
            match pairs.iter_mut().find(|(held, _)| *held == name) {
                Some(pair) => pair.1 = value,
                None => pairs.push((name, value)),
            }
        }
    }
    let mut text = String::new();
    for (name, value) in pairs {
        let _ = writeln!(text, "{name}: {value};");
    }
    text
}

/// Every `--name: value` pair of a declaration block, comments left out.
fn declarations(block: &str) -> Vec<(String, String)> {
    let mut clean = String::with_capacity(block.len());
    let mut rest = block;
    while let Some(open) = rest.find("/*") {
        clean.push_str(&rest[..open]);
        rest = rest[open..]
            .find("*/")
            .map_or("", |close| &rest[open + close + 2..]);
    }
    clean.push_str(rest);
    clean
        .split(';')
        .filter_map(|piece| {
            let (name, value) = piece.split_once(':')?;
            let name = name.trim();
            let value = value.trim();
            (name.starts_with("--") && !value.is_empty())
                .then(|| (name.to_owned(), value.to_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use gallery_kit::theme::THEMES;

    use super::{Settings, export};

    #[test]
    fn an_untouched_builder_overrides_nothing() {
        for theme in THEMES {
            let base = Settings::of(theme);
            assert!(
                base.overrides(theme, &base).is_empty(),
                "{} overrides itself",
                theme.id
            );
            assert!(base.rules(&base).is_empty());
        }
    }

    #[test]
    fn a_moved_setting_is_written_and_the_export_carries_it() {
        let theme = &THEMES[0];
        let base = Settings::of(theme);
        let mut moved = base.clone();
        moved.radius = 3.0;
        let overrides = moved.overrides(theme, &base);
        assert!(overrides.both.contains("--zui-radius-base: 3px;"));
        let css = export(theme.light_css(), &[&overrides.both]);
        assert!(css.contains("--zui-radius-base: 3px;"));
        assert_eq!(css.matches("--zui-radius-base").count(), 1);
    }
}
