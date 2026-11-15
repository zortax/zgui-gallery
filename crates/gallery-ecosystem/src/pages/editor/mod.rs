//! The zgui-editor page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::palette::EditorPaletteProps;
use examples::playground::EditorPlaygroundProps;
use examples::split::EditorSplitViewProps;
use examples::viewer::EditorViewerProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const EDITOR_PROPS: &[PropDoc] = &[
    prop!(
        "text",
        "String",
        "\"\"",
        "What the buffer starts as. Ignored when a document is given."
    ),
    prop!(
        "document",
        "Document",
        "—",
        "A buffer shared with other editors, for several views of one file."
    ),
    prop!(
        "config",
        "EditorConfig",
        "default",
        "Gutter, caret, scrolling and edit options."
    ),
    prop!(
        "language",
        "String",
        "—",
        "The registry name to highlight as, for example \"rust\"."
    ),
    prop!(
        "registry",
        "LanguageRegistry",
        "bundled",
        "The grammars the editor can highlight."
    ),
    prop!(
        "on_ready",
        "Box<dyn Fn(EditorHandle)>",
        "—",
        "Called once with the handle that drives the editor."
    ),
    prop!(
        "on_event",
        "Box<dyn Fn(EditorEvent)>",
        "—",
        "Called on every edit, selection change, scroll and context menu."
    ),
    prop!(
        "on_key",
        "KeyFilter",
        "—",
        "Sees every key first. Return true to consume it."
    ),
    prop!(
        "autofocus",
        "bool",
        "true",
        "Takes focus when mounted."
    ),
    prop!(
        "focusable",
        "bool",
        "true",
        "Whether the editor can take keyboard focus."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the editor's own."
    ),
];

const CONFIG_PROPS: &[PropDoc] = &[
    prop!(
        "gutter",
        "GutterMode",
        "Absolute",
        "Absolute, Relative (vim-style), None or a Custom label source."
    ),
    prop!(
        "cursor_style",
        "CursorStyle",
        "Bar",
        "Bar, Block, Underline or Hollow."
    ),
    prop!("blink", "bool", "true", "Whether the caret blinks."),
    prop!(
        "smooth_scroll",
        "bool",
        "true",
        "Whether wheel scrolling is animated."
    ),
    prop!(
        "scrollbar",
        "bool",
        "true",
        "Whether the view draws its own vertical scrollbar."
    ),
    prop!("scroll_lines", "f64", "3.0", "Lines per wheel notch."),
    prop!(
        "scrolloff",
        "usize",
        "0",
        "Lines kept visible above and below the caret."
    ),
    prop!(
        "edit",
        "EditOptions",
        "default",
        "auto_indent, indent, hard_tabs and read_only."
    ),
    prop!(
        "copy_on_select",
        "bool",
        "true",
        "Copies a mouse selection to the primary selection."
    ),
    prop!(
        "line_window",
        "Option<Range<usize>>",
        "None",
        "Draws only these lines and sizes the view to them."
    ),
];

const HANDLE_PROPS: &[PropDoc] = &[
    prop!(
        "command(cmd)",
        "Command",
        "—",
        "Applies a command, such as a move, edit, scroll, undo or search."
    ),
    prop!(
        "query(|snapshot| …)",
        "R",
        "—",
        "Reads the buffer, selections and search state synchronously."
    ),
    prop!(
        "set_text / set_language",
        "&str",
        "—",
        "Replaces the text, or changes the highlighting language."
    ),
    prop!(
        "set_gutter / set_cursor_style",
        "GutterMode / CursorStyle",
        "—",
        "Changes the gutter or caret without remounting."
    ),
    prop!(
        "set_edit_options",
        "EditOptions",
        "—",
        "Read-only, indentation and tabs. Shared by every view of the document."
    ),
    prop!("set_smooth_scroll", "bool", "—", "Turns smooth scrolling on or off."),
    prop!(
        "set_decorations",
        "&str, Vec<Decoration>",
        "—",
        "A named layer of highlights and squiggles, for diagnostics or search results."
    ),
    prop!(
        "cursor_position()",
        "Signal<CursorPos>",
        "—",
        "Line and column of the primary caret, for a status bar."
    ),
    prop!("revision()", "Signal<u64>", "—", "Changes with every edit."),
    prop!(
        "scroll_state()",
        "Signal<ScrollSnapshot>",
        "—",
        "The scroll position, for an external scrollbar or minimap."
    ),
    prop!(
        "caret_rect()",
        "Signal<Option<CaretRect>>",
        "—",
        "The caret's window position, for anchoring a completion popover."
    ),
];

const THEME_VARS: &[PropDoc] = &[
    prop!(
        "color / background",
        "CSS",
        "—",
        "Text and background colour."
    ),
    prop!(
        "font-family / font-size / line-height / tab-size",
        "CSS",
        "—",
        "Regular CSS on the element."
    ),
    prop!(
        "--editor-selection",
        "color",
        "info 30%",
        "The selection. --editor-selection-inactive applies when unfocused."
    ),
    prop!(
        "--editor-cursor",
        "color",
        "primary",
        "The caret. --editor-cursor-text colours the character under a block caret."
    ),
    prop!(
        "--editor-current-line",
        "color",
        "none",
        "The background of the caret's line."
    ),
    prop!(
        "--editor-gutter-bg / -fg",
        "color",
        "muted",
        "The line numbers. --editor-gutter-current-fg colours the caret's line."
    ),
    prop!(
        "--editor-scrollbar-thumb / -track",
        "color",
        "foreground 22%",
        "The scrollbar."
    ),
    prop!(
        "--syntax-{capture}",
        "color",
        "foreground",
        "One per tree-sitter capture, with dots written as hyphens."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["←", "→", "↑", "↓"],
        action: "Moves the caret; with Shift, extends the selection.",
    },
    KeyDoc {
        keys: &["Ctrl+←", "Ctrl+→"],
        action: "Moves by words.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "First non-blank character, end of line.",
    },
    KeyDoc {
        keys: &["Ctrl+Home", "Ctrl+End"],
        action: "Start and end of the document.",
    },
    KeyDoc {
        keys: &["PageUp", "PageDown"],
        action: "Moves a page.",
    },
    KeyDoc {
        keys: &["Tab", "Shift+Tab"],
        action: "Indents, or dedents the selected lines.",
    },
    KeyDoc {
        keys: &["Ctrl+A"],
        action: "Selects everything.",
    },
    KeyDoc {
        keys: &["Ctrl+C", "Ctrl+X", "Ctrl+V"],
        action: "Copy, cut and paste.",
    },
    KeyDoc {
        keys: &["Ctrl+Z", "Ctrl+Shift+Z", "Ctrl+Y"],
        action: "Undo and redo.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "zgui-editor",
            lead = "An embeddable code editor with tree-sitter highlighting, themed with CSS.",
            trail = vec!["Ecosystem"],
            crates = vec!["zgui-editor", "tree-sitter"]
        ) {
            Example(
                files = sources!["examples/playground.rs", "examples/playground.css"],
                height = "520px",
                padded = false,
                center = false
            ) {
                EditorPlayground()
            }
            Section(title = "Installation") {
                Prose(text = "Each bundled grammar is a feature. `all-languages` enables Rust, TOML, \
                              Markdown, Python, YAML, JSON and Bash.")
                CodeBlock(code = INSTALL, lang = Lang::Toml, title = "Cargo.toml")
            }
            Section(title = "Usage") {
                Prose(text = "The editor fills its container, so give the parent a definite height. \
                              Control it through the `EditorHandle` passed to `on_ready`.")
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(
                    title = "Split view",
                    description = "Two editors sharing one `Document`. Edits and undo history are \
                                   shared; caret, scroll position and gutter are not.",
                    files = sources!["examples/split.rs", "examples/split.css"],
                    height = "380px",
                    padded = false,
                    center = false
                ) {
                    EditorSplitView()
                }
                Example(
                    title = "Read-only viewer",
                    description = "`EditOptions::read_only` blocks edits. Selection, copy and scrolling \
                                   still work.",
                    files = sources!["examples/viewer.rs", "examples/viewer.css"],
                    height = "360px",
                    padded = false,
                    center = false
                ) {
                    EditorViewer()
                }
            }
            Section(title = "Theming") {
                Prose(text = "The editor is themed with CSS. `color` and `background` set the text \
                              and background, and every other colour is an inherited custom \
                              property.")
                Prose(text = "Each tree-sitter capture maps to a `--syntax-*` property, with dots \
                              written as hyphens. Unset properties fall back to the parent capture: \
                              `function.method.builtin` tries `--syntax-function-method-builtin`, \
                              then `--syntax-function-method`, then `--syntax-function`, then the \
                              text colour.")
                CodeBlock(code = THEME_CSS, lang = Lang::Css, title = "editor.css")
                Example(
                    title = "Custom palette",
                    description = "An attribute selects a set of `--syntax-*` properties built from \
                                   zgui-ui tokens.",
                    files = sources!["examples/palette.rs", "examples/palette.css"],
                    height = "380px",
                    padded = false,
                    center = false
                ) {
                    EditorPalette()
                }
                PropsTable(props = THEME_VARS, caption = "Properties the editor reads")
            }
            Section(title = "API reference") {
                PropsTable(props = EDITOR_PROPS, caption = "Editor")
                PropsTable(props = CONFIG_PROPS, caption = "EditorConfig")
                PropsTable(props = HANDLE_PROPS, caption = "EditorHandle")
            }
            Section(title = "Keyboard") {
                Prose(text = "The default keymap. An `on_key` filter can override any of these keys.")
                KeyboardTable(keys = KEYS)
            }
        }
    }
}

const INSTALL: &str = r#"[dependencies]
zgui = "0.1"
zgui-editor = { git = "https://github.com/zortax/zgui-editor", features = ["lang-rust"] }
# or every bundled grammar:
# zgui-editor = { git = "https://github.com/zortax/zgui-editor", features = ["all-languages"] }"#;

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_editor::{Editor, EditorHandle, EditorProps};

let handle = RwSignal::new_local(None::<EditorHandle>);

view! {
    column(class = "pane") {
        Editor(
            class = "code",
            text = source,
            language = "rust",
            autofocus = false,
            on_ready = Box::new(move |editor| handle.set(Some(editor))) as Box<dyn Fn(_)>
        )
        text {{move || {
            let at = handle.get().map(|h| h.cursor_position().get()).unwrap_or_default();
            format!("Ln {}, Col {}", at.line + 1, at.col + 1)
        }}}
    }
}"#;

const THEME_CSS: &str = r#".code {
    flex: 1;
    min-height: 0;
    background-color: var(--zui-color-card);
    color: var(--zui-color-card-foreground);
    font-family: "JetBrains Mono", monospace;
    font-size: 13px;
    tab-size: 4;

    --editor-selection: color-mix(in oklab, var(--zui-color-info) 30%, transparent);
    --editor-cursor: var(--zui-color-primary);
    --editor-current-line: color-mix(in oklab, var(--zui-color-foreground) 5%, transparent);
    --editor-gutter-fg: var(--zui-color-muted-foreground);

    --syntax-keyword: var(--zui-color-primary);
    --syntax-function: var(--zui-color-info);
    --syntax-string: var(--zui-color-success);
    --syntax-comment: var(--zui-color-muted-foreground);
}"#;
