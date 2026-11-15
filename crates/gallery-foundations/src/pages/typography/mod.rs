//! The Typography page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use crate::parts::RefTableProps;
use examples::families::FontFamiliesProps;
use examples::hierarchy::TypeHierarchyProps;
use examples::inline::InlineRunsProps;
use examples::transform::TextControlsProps;
use examples::wrapping::WrappingModesProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Typography",
            lead = "Register fonts, use the type tokens, and style text with the usual CSS text \
                    properties.",
            trail = vec!["Foundations"],
            crates = vec!["zgui::app::Fonts", "zgui-ui-tokens::typography"]
        ) {
            Section(
                title = "Register fonts",
                description = "Fonts must be registered before use."
            ) {
                Prose(text = "`@font-face` isn't supported. Register font files on a `Fonts` \
                              collection and pass it to `app().with_fonts(fonts)`. The second \
                              argument sets the family name; `None` uses the file's own. \
                              Register a file per weight you use, since missing weights are \
                              synthesised from the nearest face and missing italics are sheared.")
                CodeBlock(code = FONTS, lang = Lang::Rust, title = "main.rs")
                RefTable(
                    columns = "minmax(210px, auto) 1fr",
                    head = &["API", "What it does"],
                    rows = FONT_API,
                    label = "Fonts"
                )
                Example(
                    title = "Gallery fonts",
                    description = "The families registered by this gallery, at four weights.",
                    files = sources!["examples/families.rs", "examples/families.css"]
                ) {
                    FontFamilies()
                }
            }
            Section(
                title = "The type scale",
                description = "Tokens for size, line height, weight, tracking and family."
            ) {
                Prose(text = "zgui-ui-tokens declares seven sizes from `xs` to `3xl` with \
                              matching line heights, four weights, six tracking steps and a sans \
                              and mono family. Changing `--zui-type-family-sans` changes the \
                              font of every component.")
                Example(
                    title = "Type hierarchy",
                    description = "Six text styles from one scale.",
                    files = sources!["examples/hierarchy.rs", "examples/hierarchy.css"]
                ) {
                    TypeHierarchy()
                }
                row(class = "doc-row") {
                    PageLink(to = "tokens") {"All type tokens"}
                }
            }
            Section(
                title = "Inline formatting",
                description = "Mixed styles in one paragraph."
            ) {
                Prose(text = "`text` and `label` are inline. Inside a block container (`box`, \
                              `control`, `scroll`), adjacent inline children form **one** \
                              paragraph. Inside a flex container (`row`, `column`), each child \
                              is its own paragraph. So a sentence with styled words is a `box` \
                              of `text` runs.")
                Example(
                    title = "Inline runs",
                    description = "Bold, italic, code, highlight, decorations, capitals, \
                                   superscript and tabular figures in one paragraph.",
                    files = sources!["examples/inline.rs", "examples/inline.css"]
                ) {
                    InlineRuns()
                }
                Callout(kind = CalloutKind::Note) {
                    Prose(text = "`text-align` and `text-indent` apply to the block containing \
                                  the paragraph. Decoration lines are always one pixel thick; \
                                  `text-decoration-thickness` and `text-underline-offset` aren't \
                                  supported.")
                }
            }
            Section(
                title = "Wrapping and truncation",
                description = "Line breaking and overflow."
            ) {
                Prose(text = "`overflow-wrap: anywhere` breaks a long word only when it would \
                              overflow; `word-break: break-all` breaks any word. `white-space: \
                              nowrap` with `overflow: hidden` and `text-overflow: ellipsis` \
                              truncates a single line. In a flex item, a long word also needs \
                              `min-width: 0` on the item.")
                Example(
                    title = "Wrapping modes",
                    description = "Drag to change the width.",
                    files = sources!["examples/wrapping.rs", "examples/wrapping.css"]
                ) {
                    WrappingModes()
                }
            }
            Section(
                title = "Case, spacing and alignment",
                description = "Text transforms, spacing and line height."
            ) {
                Prose(text = "`text-transform`, `letter-spacing`, `word-spacing` and \
                              `line-height` require reshaping, which is the expensive step. \
                              Alignment and width changes only re-break lines. Avoid changing \
                              the former every frame.")
                Example(
                    title = "Text controls",
                    description = "Each control sets an inline style on the paragraph.",
                    files = sources!["examples/transform.rs", "examples/transform.css"]
                ) {
                    TextControls()
                }
                RefTable(
                    columns = "minmax(220px, auto) 1fr",
                    head = &["Change", "Cost"],
                    rows = COSTS,
                    label = "What a text change costs"
                )
            }
        }
    }
}

const FONTS: &str = r#"use std::sync::Arc;

use zgui::prelude::*;

macro_rules! face {
    ($file:literal) => {
        Arc::new(*include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/", $file)))
    };
}

fn main() -> Result<(), zgui::Error> {
    // Installed fonts stay available as fallbacks. `Fonts::shipped_only()` uses only what is
    // registered, which gives identical pixels on every machine.
    let fonts = Fonts::system();
    for (family, bytes) in [
        ("Inter", face!("Inter-400.ttf")),
        ("Inter", face!("Inter-600.ttf")),
        ("Newsreader", face!("Newsreader-400-italic.ttf")),
    ] {
        fonts.register(bytes, Some(family)).expect("a bundled face parses");
    }

    app()
        .with_fonts(fonts)
        // Point the sans token at the family. Every zgui-ui component follows it.
        .with_stylesheet(":root { --zui-type-family-sans: Inter, sans-serif; }")
        .run(|| view! { App() })
}"#;

const FONT_API: &[&[&str]] = &[
    &[
        "Fonts::system()",
        "Installed faces plus registered ones. The default.",
    ],
    &[
        "Fonts::shipped_only()",
        "Registered faces only; the first family also fills the generic families. Gives \
         identical output on every machine.",
    ],
    &[
        "fonts.register(data, family)",
        "Adds the faces in a font file under `family` or the file's own name. Returns \
         `FontError` for invalid data.",
    ],
    &[
        "app().with_fonts(fonts)",
        "Sets the application's fonts. Also provided as context: `use_context::<Fonts>()`.",
    ],
];

const COSTS: &[&[&str]] = &[
    &[
        "the string, font-*, line-height",
        "reshape",
    ],
    &["letter-spacing, word-spacing, text-transform", "reshape"],
    &[
        "the available width, text-align",
        "re-break only",
    ],
    &["text-overflow, overflow-wrap", "re-break only"],
    &[
        "color, background-color, opacity",
        "repaint only",
    ],
];
