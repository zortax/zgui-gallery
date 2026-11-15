//! The Item page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::ItemDemoProps;
use examples::files::ItemFilesProps;
use examples::group::ItemSettingsProps;
use examples::header::ItemHeaderFooterProps;
use examples::image::ItemImagesProps;
use examples::media::ItemMediaKindsProps;
use examples::sizes::ItemSizesProps;
use examples::variants::ItemVariantsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const ITEM: &[PropDoc] = &[
    prop!(
        "variant",
        "ItemVariant",
        "Default",
        "Default (transparent), Outline (bordered) or Muted (a faint fill)."
    ),
    prop!("size", "ItemSize", "Md", "Md, or Sm for dense lists."),
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "ItemMedia, ItemContent, ItemActions, and an optional full-width ItemHeader or ItemFooter."
    ),
];

const MEDIA: &[PropDoc] = &[
    prop!(
        "variant",
        "ItemMediaVariant",
        "Default",
        "Default, Icon (a 32px bordered tile) or Image (a 40px rounded square)."
    ),
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "An icon, avatar or image."
    ),
];

const GROUP: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes, for example a11y:label."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "Items, optionally with ItemSeparator between them."
    ),
];

const PARTS: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!("children", "Children", "—", "The content."),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Item",
            lead = "Displays content with media, a title, a description and actions.",
            trail = vec!["Components", "Display"],
            crates = vec!["zgui-ui::item"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/item.css"]) { ItemDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "An item is not interactive itself; only the controls inside it are. For a clickable row in a menu, use `MenuItem`.")
            }
            Section(title = "Examples") {
                Example(title = "Variants", description = "Default, Outline and Muted.", files = sources!["examples/variants.rs", "examples/item.css"]) {
                    ItemVariants()
                }
                Example(title = "Sizes", description = "Md and Sm.", files = sources!["examples/sizes.rs", "examples/item.css"]) {
                    ItemSizes()
                }
                Example(title = "Media", description = "An icon, an avatar and an avatar group.", files = sources!["examples/media.rs", "examples/item.css"]) {
                    ItemMediaKinds()
                }
                Example(title = "Images", description = "Cover art with the Image variant.", files = sources!["examples/image.rs", "examples/item.css"]) {
                    ItemImages()
                }
                Example(title = "Settings list", description = "An ItemGroup with separators.", files = sources!["examples/group.rs", "examples/item.css"]) {
                    ItemSettings()
                }
                Example(title = "Header and footer", description = "Full-width ItemHeader and ItemFooter.", files = sources!["examples/header.rs", "examples/item.css"]) {
                    ItemHeaderFooter()
                }
                Example(title = "With a menu", description = "Attachments with a download button and a dropdown menu.", files = sources!["examples/files.rs", "examples/item.css"]) {
                    ItemFiles()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ITEM, caption = "Item")
                PropsTable(props = MEDIA, caption = "ItemMedia")
                PropsTable(props = GROUP, caption = "ItemGroup")
                PropsTable(props = PARTS, caption = "ItemContent · ItemTitle · ItemDescription · ItemActions · ItemHeader · ItemFooter · ItemSeparator")
            }
            Section(title = "Accessibility") {
                Prose(text = "An item has no role of its own, so icon-only buttons in `ItemActions` still need an `a11y:label`. `ItemGroup` is announced as a list; name it with `a11y:label` if no heading does.")
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Item(variant = ItemVariant::Outline) {
        ItemMedia(variant = ItemMediaVariant::Icon) { Lucide(icon = lucide::FILE_TEXT) }
        ItemContent {
            ItemTitle {"report.pdf"}
            ItemDescription {"1.2 MB"}
        }
        ItemActions { Button(variant = ButtonVariant::Ghost) {"Remove"} }
    }
}"#;
