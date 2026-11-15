//! Reading colours out of a theme's CSS text, for previews.

/// The value `property` is declared with in `css`, when it is.
#[must_use]
pub fn declared_value<'a>(css: &'a str, property: &str) -> Option<&'a str> {
    let mut rest = css;
    while let Some(at) = rest.find(property) {
        let after = &rest[at + property.len()..];
        let boundary_before = rest[..at]
            .chars()
            .next_back()
            .is_none_or(|c| c.is_whitespace() || c == ';' || c == '{');
        if boundary_before && let Some(value) = after.trim_start().strip_prefix(':') {
            let end = value.find(';').unwrap_or(value.len());
            return Some(value[..end].trim());
        }
        rest = after;
    }
    None
}

/// The colours a theme preview is painted with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Swatch {
    /// The page.
    pub background: String,
    /// The text.
    pub foreground: String,
    /// A raised surface.
    pub card: String,
    /// The accent.
    pub primary: String,
    /// The text on the accent.
    pub primary_foreground: String,
    /// The secondary text.
    pub muted: String,
    /// The side panel.
    pub sidebar: String,
    /// The hairlines.
    pub border: String,
    /// Three status colours.
    pub tones: [String; 3],
}

/// Reads a [`Swatch`] out of one theme surface's declarations, falling back to neutral greys.
#[must_use]
pub fn swatch(css: &str) -> Swatch {
    let read = |name: &str, fallback: &str| {
        declared_value(css, name)
            .filter(|value| !value.starts_with("var("))
            .unwrap_or(fallback)
            .to_owned()
    };
    let background = read("--zui-color-background", "#ffffff");
    Swatch {
        foreground: read("--zui-color-foreground", "#111111"),
        card: declared_value(css, "--zui-color-card")
            .filter(|value| !value.starts_with("var("))
            .map_or_else(|| background.clone(), str::to_owned),
        primary: read("--zui-color-primary", "#333333"),
        primary_foreground: read("--zui-color-primary-foreground", "#ffffff"),
        muted: read("--zui-color-muted-foreground", "#888888"),
        sidebar: declared_value(css, "--zui-color-sidebar")
            .filter(|value| !value.starts_with("var("))
            .map_or_else(|| background.clone(), str::to_owned),
        border: read("--zui-color-border", "#dddddd"),
        tones: [
            read("--zui-color-success", "#22aa55"),
            read("--zui-color-warning", "#ddaa22"),
            read("--zui-color-destructive", "#dd3344"),
        ],
        background,
    }
}

#[cfg(test)]
mod tests {
    use super::declared_value;

    #[test]
    fn finds_whole_property_names_only() {
        let css = "--zui-color-primary-foreground: white;\n--zui-color-primary: red;";
        assert_eq!(declared_value(css, "--zui-color-primary"), Some("red"));
        assert_eq!(
            declared_value(css, "--zui-color-primary-foreground"),
            Some("white")
        );
        assert_eq!(declared_value(css, "--zui-color-ring"), None);
    }
}
