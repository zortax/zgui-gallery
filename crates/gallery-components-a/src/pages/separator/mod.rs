//! The Separator page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::SeparatorDemoProps;
use examples::sections::SeparatorSectionsProps;
use examples::styled::SeparatorStyledProps;
use examples::text::SeparatorWithTextProps;
use examples::vertical::SeparatorVerticalProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "orientation",
        "SeparatorOrientation",
        "Horizontal",
        "Horizontal or Vertical. A vertical separator stretches to the height of its row."
    ),
    prop!(
        "decorative",
        "bool",
        "true",
        "Hides the separator from screen readers. When false, it is announced as a separator."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the separator's own. Set the colour with background-color."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Separator",
            lead = "Visually or semantically separates content.",
            trail = vec!["Components", "Layout"],
            crates = vec!["zgui-ui::separator"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/separator.css"]) { SeparatorDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Vertical", description = "Separators in a toolbar and a metadata line.", files = sources!["examples/vertical.rs", "examples/vertical.css"]) {
                    SeparatorVertical()
                }
                Example(title = "With text", description = "A separator with a label in the middle.", files = sources!["examples/text.rs", "examples/text.css"]) {
                    SeparatorWithText()
                }
                Example(title = "Sections", description = "A receipt. The last separator is not decorative.", files = sources!["examples/sections.rs", "examples/sections.css"]) {
                    SeparatorSections()
                }
                Example(title = "Custom styles", description = "Custom colours, sizes and a gradient.", files = sources!["examples/styled.rs", "examples/styled.css"]) {
                    SeparatorStyled()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "Separator")
            }
            Section(title = "Accessibility") {
                Prose(text = "`decorative` defaults to true because most separators only repeat structure that headings already convey. Set it to false when the separator itself marks a boundary.")
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Separator()
    Separator(orientation = SeparatorOrientation::Vertical)
}"#;
