//! What the gallery opens with, and remembering it between runs.
//!
//! The state file is `$XDG_CONFIG_HOME/zgui-gallery/state` (or `~/.config/...`), one `key=value`
//! per line. The environment variables `GALLERY_PAGE`, `GALLERY_THEME` and `GALLERY_SCHEME`
//! override it, which is how the `shots` example opens a given page.

use std::path::PathBuf;

use zgui_ui_tokens::ColorScheme;

/// The page, theme and scheme the gallery opens with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Startup {
    /// The slug of the first page.
    pub page: String,
    /// The theme id.
    pub theme: String,
    /// The scheme.
    pub scheme: ColorScheme,
    /// Whether changes are written back to the state file.
    pub remember: bool,
}

impl Default for Startup {
    fn default() -> Self {
        Self {
            page: "introduction".to_owned(),
            theme: "zinc".to_owned(),
            scheme: ColorScheme::Dark,
            remember: false,
        }
    }
}

impl Startup {
    /// Reads the state file, then the environment overrides.
    #[must_use]
    pub fn load() -> Self {
        let mut startup = Self {
            remember: true,
            ..Self::default()
        };
        if let Some(text) = state_path().and_then(|path| std::fs::read_to_string(path).ok()) {
            for line in text.lines() {
                if let Some((key, value)) = line.split_once('=') {
                    startup.set(key.trim(), value.trim());
                }
            }
        }
        for (key, var) in [
            ("page", "GALLERY_PAGE"),
            ("theme", "GALLERY_THEME"),
            ("scheme", "GALLERY_SCHEME"),
        ] {
            if let Ok(value) = std::env::var(var) {
                startup.set(key, &value);
                startup.remember = false;
            }
        }
        startup
    }

    /// Applies one `key=value` pair.
    pub fn set(&mut self, key: &str, value: &str) {
        match key {
            "page" => value.clone_into(&mut self.page),
            "theme" => value.clone_into(&mut self.theme),
            "scheme" => {
                self.scheme = match value {
                    "light" => ColorScheme::Light,
                    "system" => ColorScheme::System,
                    _ => ColorScheme::Dark,
                };
            }
            _ => {}
        }
    }
}

/// Writes the state file. Errors are ignored: remembering is a convenience.
pub(crate) fn save(page: &str, theme: &str, scheme: ColorScheme) {
    let Some(path) = state_path() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(
        path,
        format!("page={page}\ntheme={theme}\nscheme={}\n", scheme.name()),
    );
}

fn state_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("zgui-gallery").join("state"))
}
