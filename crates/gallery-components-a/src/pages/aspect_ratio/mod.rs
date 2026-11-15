//! The Aspect Ratio page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::AspectRatioDemoProps;
use examples::gallery::AspectRatioGalleryProps;
use examples::ratios::AspectRatioRatiosProps;
use examples::video::AspectRatioVideoProps;
use examples::widths::AspectRatioWidthsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "ratio",
        "f32",
        "1.0",
        "Width divided by height, e.g. 16.0 / 9.0. Not reactive."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the box's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "The content. Each direct child fills the box."
    ),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Aspect Ratio",
            lead = "Displays content within a desired ratio.",
            trail = vec!["Components", "Layout"],
            crates = vec!["zgui-ui::aspect_ratio"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/ratio.css"]) { AspectRatioDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Common ratios", description = "Four common ratios.", files = sources!["examples/ratios.rs", "examples/ratio.css"]) {
                    AspectRatioRatios()
                }
                Example(title = "At any width", description = "A 16 : 9 box at three widths.", files = sources!["examples/widths.rs", "examples/widths.css"]) {
                    AspectRatioWidths()
                }
                Example(title = "Video player", description = "A poster with overlaid controls.", files = sources!["examples/video.rs", "examples/video.css"]) {
                    AspectRatioVideo()
                }
                Example(title = "Photo grid", description = "Square tiles in a grid.", files = sources!["examples/gallery.rs", "examples/gallery.css"]) {
                    AspectRatioGallery()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "AspectRatio")
            }
            Section(title = "Accessibility") {
                Prose(text = "The box has no role; only its content is announced. Label meaningful images with `a11y:label` and hide decorative ones with `a11y:hidden`.")
                Callout(kind = CalloutKind::Tip, title = "Loading placeholders") {
                    Prose(text = "Put a Skeleton inside an AspectRatio while an image loads to reserve its space.")
                    row(class = "doc-row") { PageLink(to = "skeleton") {"Skeleton"} }
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

// .cover { object-fit: cover; }

view! {
    AspectRatio(ratio = 16.0 / 9.0) {
        image(src = "cover.png", class = "cover")
    }
}"#;
