//! Sample files the editors on these pages open: one per bundled language, and a small crate the
//! IDE block browses.

/// A language an editor on these pages can highlight: its registry name, what a picker shows,
/// and the sample it opens with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SampleLanguage {
    /// The name in the language registry.
    pub name: &'static str,
    /// What a picker shows.
    pub label: &'static str,
    /// The file the sample is named after.
    pub file: &'static str,
    /// The text.
    pub text: &'static str,
}

pub const LEXER_RS: &str = include_str!("files/lexer.rs");
pub const MAIN_RS: &str = include_str!("files/main.rs");
pub const EVAL_RS: &str = include_str!("files/eval.rs");
pub const CARGO_TOML: &str = include_str!("files/manifest.toml");
pub const README_MD: &str = include_str!("files/readme.md");
pub const FETCH_PY: &str = include_str!("files/fetch.py");
pub const CI_YAML: &str = include_str!("files/ci.yaml");
pub const THEME_JSON: &str = include_str!("files/theme.json");
pub const RELEASE_SH: &str = include_str!("files/release.sh");
pub const THEME_CSS: &str = include_str!("files/theme.css");

/// Every language of the playground, in picker order.
pub const LANGUAGES: &[SampleLanguage] = &[
    SampleLanguage {
        name: "rust",
        label: "Rust",
        file: "lexer.rs",
        text: LEXER_RS,
    },
    SampleLanguage {
        name: "toml",
        label: "TOML",
        file: "Cargo.toml",
        text: CARGO_TOML,
    },
    SampleLanguage {
        name: "markdown",
        label: "Markdown",
        file: "README.md",
        text: README_MD,
    },
    SampleLanguage {
        name: "python",
        label: "Python",
        file: "fetch.py",
        text: FETCH_PY,
    },
    SampleLanguage {
        name: "yaml",
        label: "YAML",
        file: "ci.yaml",
        text: CI_YAML,
    },
    SampleLanguage {
        name: "json",
        label: "JSON",
        file: "theme.json",
        text: THEME_JSON,
    },
    SampleLanguage {
        name: "bash",
        label: "Bash",
        file: "release.sh",
        text: RELEASE_SH,
    },
    SampleLanguage {
        name: "css",
        label: "CSS",
        file: "theme.css",
        text: THEME_CSS,
    },
];

/// The sample for the language registered as `name`, or the Rust one.
#[must_use]
pub fn sample(name: &str) -> &'static SampleLanguage {
    LANGUAGES
        .iter()
        .find(|language| language.name == name)
        .unwrap_or(&LANGUAGES[0])
}
