//! The Empty page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::avatar::EmptyAvatarProps;
use examples::background::EmptyBackgroundProps;
use examples::demo::EmptyDemoProps;
use examples::list::EmptyListProps;
use examples::outline::EmptyOutlineProps;
use examples::search::EmptySearchProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const EMPTY: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after its own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "An EmptyHeader, then an EmptyContent."
    ),
];

const MEDIA: &[PropDoc] = &[
    prop!(
        "variant",
        "EmptyMediaVariant",
        "Default",
        "Default (for avatars or images) or Icon (a muted tile)."
    ),
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes."
    ),
    prop!("children", "Children", "—", "An icon, avatar or image."),
];

const PARTS: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "The content. EmptyHeader and EmptyContent are at most 384px wide."
    ),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Empty",
            lead = "Use the Empty component to display an empty state.",
            trail = vec!["Components", "Feedback"],
            crates = vec!["zgui-ui::empty"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/empty.css"], min_height = "360px") {
                EmptyDemo()
            }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "Put the action that fills the view, such as \"Create project\", in `EmptyContent`.")
            }
            Section(title = "Examples") {
                Example(title = "Outline", description = "A dashed border.", files = sources!["examples/outline.rs", "examples/empty.css"]) {
                    EmptyOutline()
                }
                Example(title = "Background", description = "A muted gradient background.", files = sources!["examples/background.rs", "examples/empty.css"]) {
                    EmptyBackground()
                }
                Example(title = "Avatars", description = "An avatar group as the media.", files = sources!["examples/avatar.rs", "examples/empty.css"]) {
                    EmptyAvatar()
                }
                Example(title = "Not found", description = "A 404 page with a search field.", files = sources!["examples/search.rs", "examples/empty.css"], min_height = "380px") {
                    EmptySearch()
                }
                Example(title = "When a list empties", description = "Complete every task to see the empty state.", files = sources!["examples/list.rs", "examples/list.css"]) {
                    EmptyList()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = EMPTY, caption = "Empty")
                PropsTable(props = MEDIA, caption = "EmptyMedia")
                PropsTable(props = PARTS, caption = "EmptyHeader · EmptyTitle · EmptyDescription · EmptyContent")
            }
            Section(title = "Accessibility") {
                Prose(text = "Empty has no role. The media is hidden from screen readers, so make sure the title says what is empty.")
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Empty {
        EmptyHeader {
            EmptyMedia(variant = EmptyMediaVariant::Icon) { Lucide(icon = lucide::INBOX) }
            EmptyTitle {"No messages"}
            EmptyDescription {"Anything sent to you will show up here."}
        }
        EmptyContent { Button {"Write one"} }
    }
}"#;
