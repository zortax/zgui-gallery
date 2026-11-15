//! The gallery's themes: a registry of hand-made themes, the state that selects one, and the
//! provider that puts the selection into the window.
//!
//! A gallery theme is three CSS files in `assets/themes/<id>/`:
//!
//! | File | Contents | Reaches |
//! |---|---|---|
//! | `light.css`, `dark.css` | custom-property declarations, `--zui-*` and any other | `ThemeProvider` and a `:root` sheet |
//! | `extras.css` | ordinary rules that restyle components | a sheet installed while the theme is active |
//!
//! `Theme::with_css` keeps only the `--zui-*` names, so the provider also installs the same
//! declarations as a `:root` sheet. That sheet carries the `--syntax-*`, `--editor-*`,
//! `--terminal-*` and `--gallery-*` names that zgui-editor, zgui-terminal and the gallery read.

mod fonts;
mod preview;
mod provider;
mod registry;
mod state;
mod swatch;

pub use fonts::{FONT_FAMILIES, gallery_fonts};
pub use preview::{ThemePreview, ThemePreviewProps};
pub use provider::{GalleryThemeProvider, GalleryThemeProviderProps, vars_sheet};
pub use registry::{GalleryTheme, Schemes, THEMES, theme_by_id};
pub use state::{Overrides, ThemeState, use_theme_state};
pub use swatch::{Swatch, declared_value, swatch};
