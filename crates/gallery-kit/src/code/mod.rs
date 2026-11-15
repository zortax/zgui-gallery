//! Read-only, highlighted, copyable code.
//!
//! A [`CodeBlock`] is a zgui-editor `Editor` in read-only mode. It selects and copies like any
//! editor, highlights through tree-sitter and takes its colours from the theme's `--syntax-*`
//! properties. A [`SourceFile`] names one file of an example for the code panel of an
//! [`Example`](crate::docs::Example).

mod block;
mod copy;
mod lang;
mod registry;

pub use block::{CodeBlock, CodeBlockProps};
pub use copy::{CopyButton, CopyButtonProps, copy_text, use_copy};
pub use lang::Lang;
pub use registry::languages;

/// One file of an example: its name, its language and its text.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SourceFile {
    /// The name shown on the file tab, for example `variants.rs`.
    pub name: &'static str,
    /// How to highlight it.
    pub lang: Lang,
    /// The text.
    pub source: &'static str,
}

impl SourceFile {
    /// A file whose language is read from the extension of `name`.
    #[must_use]
    pub const fn new(name: &'static str, source: &'static str) -> Self {
        Self {
            name,
            lang: Lang::from_file_name(name),
            source,
        }
    }

    /// The text with the gallery-only lines removed: a line that ends in `// gallery:hide` and
    /// everything between `// gallery:hide-start` and `// gallery:hide-end`.
    #[must_use]
    pub fn display_source(&self) -> String {
        strip_hidden(self.source)
    }
}

/// Removes the lines a reader does not need from `source`. See [`SourceFile::display_source`].
#[must_use]
pub fn strip_hidden(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut hiding = false;
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.ends_with("gallery:hide-start") {
            hiding = true;
            continue;
        }
        if trimmed.ends_with("gallery:hide-end") {
            hiding = false;
            continue;
        }
        if hiding || trimmed.ends_with("gallery:hide") {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    while out.ends_with("\n\n") {
        out.pop();
    }
    out
}

/// A [`SourceFile`] read with `include_str!`, relative to the calling file.
///
/// ```ignore
/// Example(files = &[source!("examples/variants.rs"), source!("examples/variants.css")]) { .. }
/// ```
#[macro_export]
macro_rules! source {
    ($path:literal) => {
        $crate::code::SourceFile::new($crate::code::file_name($path), include_str!($path))
    };
}

/// A `&'static [SourceFile]` of files read with `include_str!`, relative to the calling file.
///
/// ```ignore
/// Example(files = sources!["examples/variants.rs", "examples/variants.css"]) { .. }
/// ```
#[macro_export]
macro_rules! sources {
    ($($path:literal),+ $(,)?) => {{
        const FILES: &[$crate::code::SourceFile] = &[$(
            $crate::code::SourceFile::new($crate::code::file_name($path), include_str!($path))
        ),+];
        FILES
    }};
}

/// The last component of `path`.
#[must_use]
pub const fn file_name(path: &'static str) -> &'static str {
    let bytes = path.as_bytes();
    let mut index = bytes.len();
    while index > 0 {
        if bytes[index - 1] == b'/' {
            let (_, tail) = bytes.split_at(index);
            // A suffix of a valid string that starts after an ASCII byte is valid.
            return match core::str::from_utf8(tail) {
                Ok(name) => name,
                Err(_) => path,
            };
        }
        index -= 1;
    }
    path
}

#[cfg(test)]
mod tests {
    use super::{file_name, strip_hidden};

    #[test]
    fn file_names_drop_the_directories() {
        assert_eq!(file_name("examples/button/variants.rs"), "variants.rs");
        assert_eq!(file_name("plain.css"), "plain.css");
    }

    #[test]
    fn hidden_lines_and_ranges_disappear() {
        let source = "a\nb // gallery:hide\n// gallery:hide-start\nc\n// gallery:hide-end\nd\n";
        assert_eq!(strip_hidden(source), "a\nd\n");
    }
}
