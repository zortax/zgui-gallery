//! Every theme the gallery ships.

/// Which schemes a theme provides.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Schemes {
    /// A light and a dark surface.
    Both,
    /// One dark surface, used for both slots.
    DarkOnly,
}

/// One theme: its metadata and its three CSS files.
#[derive(Debug, PartialEq, Eq)]
pub struct GalleryTheme {
    /// The directory name under `assets/themes`, and the persisted name.
    pub id: &'static str,
    /// What the picker shows.
    pub name: &'static str,
    /// One sentence about the character of the theme.
    pub description: &'static str,
    /// Short words for the theme gallery, such as `flat` or `glass`.
    pub tags: &'static [&'static str],
    /// Which schemes the theme provides.
    pub schemes: Schemes,
    /// The monospace family that zgui-terminal is configured with, which does not read CSS.
    pub mono_font: &'static str,
    /// The light declarations.
    pub light: &'static str,
    /// The dark declarations.
    pub dark: &'static str,
    /// Component rules applied while the theme is active.
    pub extras: &'static str,
}

impl GalleryTheme {
    /// The declarations for the light slot. A dark-only theme answers its dark set.
    #[must_use]
    pub fn light_css(&self) -> &'static str {
        match self.schemes {
            Schemes::Both => self.light,
            Schemes::DarkOnly => self.dark,
        }
    }

    /// The declarations for the dark slot.
    #[must_use]
    pub fn dark_css(&self) -> &'static str {
        self.dark
    }
}

macro_rules! themes {
    ($(
        $id:literal => {
            name: $name:literal,
            description: $description:literal,
            tags: [$($tag:literal),*],
            schemes: $schemes:ident,
            mono: $mono:literal $(,)?
        }
    ),* $(,)?) => {
        /// Every theme, in picker order.
        pub static THEMES: &[GalleryTheme] = &[$(
            GalleryTheme {
                id: $id,
                name: $name,
                description: $description,
                tags: &[$($tag),*],
                schemes: Schemes::$schemes,
                mono_font: $mono,
                light: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/themes/", $id, "/light.css")),
                dark: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/themes/", $id, "/dark.css")),
                extras: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/themes/", $id, "/extras.css")),
            }
        ),*];
    };
}

themes! {
    "zinc" => {
        name: "Zinc",
        description: "The stock zgui-ui look: neutral greys, 10px corners and quick, quiet motion.",
        tags: ["default", "neutral"],
        schemes: Both,
        mono: "Geist Mono",
    },
    "holo" => {
        name: "Holo",
        description: "Holokube's look: flat tonal planes, tight spacing and fast motion.",
        tags: ["flat", "compact"],
        schemes: Both,
        mono: "Geist Mono",
    },
    "brutalist" => {
        name: "Brutalist",
        description: "Square corners, heavy black borders, hard offset shadows and uppercase labels.",
        tags: ["bold", "square", "playful"],
        schemes: Both,
        mono: "JetBrains Mono",
    },
    "oldworld" => {
        name: "Oldworld",
        description: "zdt's muted pastels on charcoal or warm paper, a 3px step and 6px corners.",
        tags: ["muted", "compact"],
        schemes: Both,
        mono: "JetBrains Mono",
    },
    "catppuccin" => {
        name: "Catppuccin",
        description: "Latte and Mocha: pastels, 12px corners, a soft 200ms ease and pastel focus halos.",
        tags: ["pastel", "soft", "rounded"],
        schemes: Both,
        mono: "JetBrains Mono",
    },
    "rose-pine" => {
        name: "Rosé Pine",
        description: "Dawn and Main: Newsreader headings, 14px corners and slow fades.",
        tags: ["elegant", "serif", "slow"],
        schemes: Both,
        mono: "Geist Mono",
    },
    "nord" => {
        name: "Nord",
        description: "A cool blue palette with hairline borders, frosted popovers and calm motion.",
        tags: ["calm", "cool", "frosted"],
        schemes: Both,
        mono: "JetBrains Mono",
    },
    "tokyo-night" => {
        name: "Tokyo Night",
        description: "Day and Night: glowing focus rings and neon tab underlines.",
        tags: ["neon", "glow"],
        schemes: Both,
        mono: "JetBrains Mono",
    },
    "gruvbox" => {
        name: "Gruvbox Retro",
        description: "Warm retro colours, 2px borders, bold labels, monospace headings and pressable buttons.",
        tags: ["retro", "warm", "chunky"],
        schemes: Both,
        mono: "JetBrains Mono",
    },
    "solarized" => {
        name: "Solarized",
        description: "The canonical sixteen colours, with filled fields and square tags.",
        tags: ["classic", "precise"],
        schemes: Both,
        mono: "JetBrains Mono",
    },
    "dracula" => {
        name: "Dracula",
        description: "Purple, pink and green, 10px corners, offset focus rings and slight overshoot.",
        tags: ["vivid", "dark"],
        schemes: Both,
        mono: "JetBrains Mono",
    },
    "phosphor" => {
        name: "Phosphor",
        description: "A green CRT: VT323 everywhere, glowing glyphs, scanlines, square corners and no motion.",
        tags: ["crt", "retro", "mono"],
        schemes: DarkOnly,
        mono: "JetBrains Mono",
    },
    "aurora" => {
        name: "Aurora Glass",
        description: "Translucent blurred panes over a gradient mesh, 20px corners and springy motion.",
        tags: ["glass", "gradient", "springy"],
        schemes: Both,
        mono: "Geist Mono",
    },
    "synthwave" => {
        name: "Synthwave",
        description: "Magenta and cyan neon on deep indigo, a sunset grid and glowing gradient buttons.",
        tags: ["neon", "gradient", "dark"],
        schemes: DarkOnly,
        mono: "JetBrains Mono",
    },
    "editorial" => {
        name: "Editorial Paper",
        description: "Newsreader throughout, warm paper, hairline rules and roomy spacing.",
        tags: ["serif", "paper", "roomy"],
        schemes: Both,
        mono: "Geist Mono",
    },
    "bubblegum" => {
        name: "Bubblegum",
        description: "Pastels, Nunito, pill controls, chunky 3D buttons and bouncy surfaces.",
        tags: ["playful", "pill", "bouncy"],
        schemes: Both,
        mono: "Geist Mono",
    },
    "cupertino" => {
        name: "Cupertino",
        description: "Inter, system blue, layered soft shadows and a translucent sidebar.",
        tags: ["native", "translucent"],
        schemes: Both,
        mono: "Geist Mono",
    },
    "dense" => {
        name: "Dense Pro",
        description: "12 and 13px type, a 3px step, 26px controls and instant motion.",
        tags: ["dense", "compact", "instant"],
        schemes: Both,
        mono: "JetBrains Mono",
    },
    "accessible" => {
        name: "Large & Accessible",
        description: "High contrast, 16 to 18px type, 44px targets, thick focus rings and minimal motion.",
        tags: ["a11y", "high contrast", "large"],
        schemes: Both,
        mono: "JetBrains Mono",
    },
}

/// Finds a theme by its id.
#[must_use]
pub fn theme_by_id(id: &str) -> Option<&'static GalleryTheme> {
    THEMES.iter().find(|theme| theme.id == id)
}

#[cfg(test)]
mod tests {
    use zgui_ui_tokens::Theme;

    use super::THEMES;

    #[test]
    fn ids_are_unique() {
        for (index, theme) in THEMES.iter().enumerate() {
            assert!(
                THEMES[index + 1..].iter().all(|other| other.id != theme.id),
                "{} is listed twice",
                theme.id
            );
        }
    }

    #[test]
    fn every_theme_sets_the_core_tokens() {
        const CORE: &[&str] = &[
            "--zui-color-background",
            "--zui-color-foreground",
            "--zui-color-primary",
            "--zui-color-primary-foreground",
            "--zui-color-border",
            "--zui-color-ring",
            "--zui-radius-base",
        ];
        for theme in THEMES {
            for (scheme, css) in [("light", theme.light_css()), ("dark", theme.dark_css())] {
                let mut parsed = Theme::light();
                let applied = parsed.apply_css(css);
                assert!(
                    applied >= 20,
                    "{} {scheme} applies only {applied} tokens",
                    theme.id
                );
                for name in CORE {
                    assert!(
                        css.contains(&format!("{name}:")),
                        "{} {scheme} misses {name}",
                        theme.id
                    );
                }
            }
        }
    }
}
