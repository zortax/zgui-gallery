//! The languages a code block can show.

/// How a code block highlights its text.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    /// Rust.
    Rust,
    /// CSS.
    Css,
    /// TOML, for manifests.
    Toml,
    /// A shell session.
    Bash,
    /// JSON.
    Json,
    /// Markdown.
    Markdown,
    /// Python.
    Python,
    /// YAML.
    Yaml,
    /// No highlighting.
    Plain,
}

impl Lang {
    /// The language of a file, read from its extension.
    #[must_use]
    pub const fn from_file_name(name: &str) -> Self {
        let bytes = name.as_bytes();
        if ends_with(bytes, b".rs") {
            Self::Rust
        } else if ends_with(bytes, b".css") {
            Self::Css
        } else if ends_with(bytes, b".toml") {
            Self::Toml
        } else if ends_with(bytes, b".sh") {
            Self::Bash
        } else if ends_with(bytes, b".json") {
            Self::Json
        } else if ends_with(bytes, b".md") {
            Self::Markdown
        } else if ends_with(bytes, b".py") {
            Self::Python
        } else if ends_with(bytes, b".yaml") || ends_with(bytes, b".yml") {
            Self::Yaml
        } else {
            Self::Plain
        }
    }

    /// The registry name, or `None` for plain text.
    #[must_use]
    pub const fn registry_name(self) -> Option<&'static str> {
        match self {
            Self::Rust => Some("rust"),
            Self::Css => Some("css"),
            Self::Toml => Some("toml"),
            Self::Bash => Some("bash"),
            Self::Json => Some("json"),
            Self::Markdown => Some("markdown"),
            Self::Python => Some("python"),
            Self::Yaml => Some("yaml"),
            Self::Plain => None,
        }
    }

    /// The badge text.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Css => "CSS",
            Self::Toml => "TOML",
            Self::Bash => "Shell",
            Self::Json => "JSON",
            Self::Markdown => "Markdown",
            Self::Python => "Python",
            Self::Yaml => "YAML",
            Self::Plain => "Text",
        }
    }
}

/// Whether `bytes` ends with `suffix`, usable in a `const fn`.
const fn ends_with(bytes: &[u8], suffix: &[u8]) -> bool {
    if bytes.len() < suffix.len() {
        return false;
    }
    let start = bytes.len() - suffix.len();
    let mut index = 0;
    while index < suffix.len() {
        if bytes[start + index] != suffix[index] {
            return false;
        }
        index += 1;
    }
    true
}
