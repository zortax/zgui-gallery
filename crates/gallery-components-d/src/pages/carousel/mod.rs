//! The Carousel page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::CarouselControlledProps;
use examples::demo::CarouselDemoProps;
use examples::photos::CarouselPhotosProps;
use examples::sizes::CarouselSizesProps;
use examples::vertical::CarouselVerticalProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const CAROUSEL: &[PropDoc] = &[
    prop!(
        "index",
        "Binding<usize>",
        "—",
        "Controlled index of the current slide. A writable signal is updated on change."
    ),
    prop!(
        "default_index",
        "usize",
        "0",
        "Initial slide index, when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<usize>>",
        "None",
        "Called with the new index after each step."
    ),
    prop!(
        "orientation",
        "Orientation",
        "Horizontal",
        "Horizontal or Vertical. From zgui_ui_primitives."
    ),
    prop!(
        "wrap",
        "bool",
        "false",
        "Wraps from the last slide to the first and back."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name of the carousel."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the root element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the root's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "A CarouselContent and, optionally, CarouselPrevious and CarouselNext."
    ),
];

const CONTENT: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the track's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes. The track publishes --zui-carousel-index and --zui-carousel-offset."
    ),
    prop!("children", "Children", "—", "CarouselItems."),
];

const ITEM: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the slide's own. Set flex-basis here to show several slides at once."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "The slide. Announced as slide n of m."
    ),
];

const ARROWS: &[PropDoc] = &[
    prop!(
        "label",
        "String",
        "\"Previous slide\" / \"Next slide\"",
        "The accessible name."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the arrow's own. Arrows sit 48px outside the strip."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["←", "→"],
        action: "Steps a horizontal carousel when focus is inside it.",
    },
    KeyDoc {
        keys: &["↑", "↓"],
        action: "Steps a vertical carousel.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves to the arrows and to controls inside the slides.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Activates the focused arrow. Arrows disable at the ends unless wrap is set.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Carousel",
            lead = "Displays slides one at a time, with previous and next controls.",
            trail = vec!["Components", "Display"],
            crates = vec!["zgui-ui::carousel"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { CarouselDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(
                    title = "Sizes",
                    description = "A flex-basis on CarouselItem shows several slides at once. Each step moves one slide.",
                    files = sources!["examples/sizes.rs", "examples/sizes.css"]
                ) { CarouselSizes() }
                Example(
                    title = "Photos",
                    description = "Image-like cards with captions, two in view.",
                    files = sources!["examples/photos.rs", "examples/photos.css"]
                ) { CarouselPhotos() }
                Example(
                    title = "Controlled with wrap",
                    description = "An RwSignal<usize> as index, driven by custom buttons and dots. wrap = true loops around.",
                    files = sources!["examples/controlled.rs", "examples/controlled.css"]
                ) { CarouselControlled() }
                Example(
                    title = "Vertical",
                    description = "Orientation::Vertical with arrows above and below.",
                    files = sources!["examples/vertical.rs", "examples/vertical.css"]
                ) { CarouselVertical() }
            }
            Section(title = "API reference") {
                PropsTable(props = CAROUSEL, caption = "Carousel")
                PropsTable(props = CONTENT, caption = "CarouselContent")
                PropsTable(props = ITEM, caption = "CarouselItem")
                PropsTable(props = ARROWS, caption = "CarouselPrevious / CarouselNext")
                Prose(text = "Inside the carousel, `CarouselContext::current()` provides `index()`, `count()`, `has_previous()`, `has_next()`, `previous()` and `next()`.")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The carousel is a group with the role description \"carousel\". Each slide is announced as \"slide n of m\".")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Carousel(label = "Photographs") {
        CarouselContent {
            CarouselItem { text {"One"} }
            CarouselItem { text {"Two"} }
            CarouselItem { text {"Three"} }
        }
        CarouselPrevious()
        CarouselNext()
    }
}"#;
