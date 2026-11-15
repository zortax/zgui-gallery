//! The project the IDE shows: a handful of files held in memory, one `Document` each.

use std::cell::Cell;
use std::rc::Rc;

use gallery_kit::icons::lucide;
use zgui_editor::Document;

use crate::samples;

/// One file of the workspace.
#[derive(Clone)]
pub struct WorkspaceFile {
    /// The path from the project root, which is also the file's identity.
    pub path: &'static str,
    /// The language registry name.
    pub language: &'static str,
    /// What the status bar calls the language.
    pub label: &'static str,
    /// The text and its history. It lives as long as the workspace, so a file keeps its edits and
    /// its undo history while its tab is closed.
    pub document: Document,
    /// The revision that was last saved.
    pub saved: Rc<Cell<u64>>,
}

impl WorkspaceFile {
    fn new(path: &'static str, language: &'static str, label: &'static str, text: &str) -> Self {
        let document = Document::new(text);
        let saved = Rc::new(Cell::new(document.revision()));
        Self {
            path,
            language,
            label,
            document,
            saved,
        }
    }

    /// Whether the text changed since the last save.
    pub fn is_dirty(&self) -> bool {
        self.document.revision() != self.saved.get()
    }

    /// Marks the current text as saved.
    pub fn save(&self) {
        self.saved.set(self.document.revision());
    }
}

/// The icon a file is shown with.
pub fn icon_for(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("rs") => lucide::FILE_CODE,
        Some("toml" | "yaml") => lucide::FILE_COG,
        Some("md") => lucide::FILE_TEXT,
        Some("json") => lucide::BRACES,
        Some("css") => lucide::HASH,
        Some("sh") => lucide::SQUARE_TERMINAL,
        _ => lucide::FILE,
    }
}

/// Every file of the project.
pub fn files() -> Vec<WorkspaceFile> {
    vec![
        WorkspaceFile::new(
            ".github/workflows/ci.yaml",
            "yaml",
            "YAML",
            samples::CI_YAML,
        ),
        WorkspaceFile::new("assets/theme.css", "css", "CSS", samples::THEME_CSS),
        WorkspaceFile::new("scripts/release.sh", "bash", "Shell", samples::RELEASE_SH),
        WorkspaceFile::new("src/eval.rs", "rust", "Rust", samples::EVAL_RS),
        WorkspaceFile::new("src/lexer.rs", "rust", "Rust", samples::LEXER_RS),
        WorkspaceFile::new("src/main.rs", "rust", "Rust", samples::MAIN_RS),
        WorkspaceFile::new("Cargo.toml", "toml", "TOML", samples::CARGO_TOML),
        WorkspaceFile::new("README.md", "markdown", "Markdown", samples::README_MD),
        WorkspaceFile::new("theme.json", "json", "JSON", samples::THEME_JSON),
    ]
}

/// A folder or a file of the tree.
pub enum Entry {
    /// A folder: its name and what it holds.
    Folder(&'static str, &'static [Entry]),
    /// A file, by its path.
    File(&'static str),
}

/// The project tree, folders first.
pub const TREE: &[Entry] = &[
    Entry::Folder(
        ".github",
        &[Entry::Folder(
            "workflows",
            &[Entry::File(".github/workflows/ci.yaml")],
        )],
    ),
    Entry::Folder("assets", &[Entry::File("assets/theme.css")]),
    Entry::Folder("scripts", &[Entry::File("scripts/release.sh")]),
    Entry::Folder(
        "src",
        &[
            Entry::File("src/eval.rs"),
            Entry::File("src/lexer.rs"),
            Entry::File("src/main.rs"),
        ],
    ),
    Entry::File("Cargo.toml"),
    Entry::File("README.md"),
    Entry::File("theme.json"),
];
