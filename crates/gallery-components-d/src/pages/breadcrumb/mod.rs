//! The Breadcrumb page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::BreadcrumbDemoProps;
use examples::dropdown::BreadcrumbDropdownProps;
use examples::icons::BreadcrumbWithIconsProps;
use examples::interactive::BreadcrumbInteractiveProps;
use examples::separator::BreadcrumbCustomSeparatorProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const BREADCRUMB: &[PropDoc] = &[
    prop!(
        "label",
        "String",
        "\"Breadcrumb\"",
        "The accessible name of the navigation region."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the trail's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!("children", "Children", "—", "One BreadcrumbList."),
];

const LIST: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the list's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "BreadcrumbItems with BreadcrumbSeparators between them."
    ),
];

const ITEM: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the item's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "A BreadcrumbLink, a BreadcrumbPage, an ellipsis or a menu."
    ),
];

const LINK: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the link's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes and listeners. There is no href: navigate in on:click."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The label, with or without icons."
    ),
];

const PAGE_PART: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the page's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "The current page's name. Announced as current and not focusable."
    ),
];

const SEPARATOR: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the separator's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Option<Children>",
        "None",
        "A custom separator. Without children a chevron is drawn."
    ),
];

const ELLIPSIS: &[PropDoc] = &[
    prop!(
        "label",
        "String",
        "\"More\"",
        "The accessible name of the collapsed entries."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the ellipsis's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus to the next link. The current page is skipped.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Activates the focused link.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Breadcrumb",
            lead = "Displays the path to the current resource using a hierarchy of links.",
            trail = vec!["Components", "Navigation"],
            crates = vec!["zgui-ui::breadcrumb"]
        ) {
            Example(files = sources!["examples/demo.rs"]) { BreadcrumbDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(
                    title = "Custom separator",
                    description = "Pass children to BreadcrumbSeparator to replace the chevron with an icon or text.",
                    files = sources!["examples/separator.rs"]
                ) { BreadcrumbCustomSeparator() }
                Example(
                    title = "With icons",
                    description = "Icons in links and the page. An icon-only link needs an a11y:label.",
                    files = sources!["examples/icons.rs", "examples/icons.css"]
                ) { BreadcrumbWithIcons() }
                Example(
                    title = "Dropdown",
                    description = "A DropdownMenu inside an item switches between sibling pages.",
                    files = sources!["examples/dropdown.rs"]
                ) { BreadcrumbDropdown() }
                Example(
                    title = "Driven by state",
                    description = "A trail built from a path signal. Press a crumb to go up or a folder to go down.",
                    files = sources!["examples/interactive.rs", "examples/interactive.css"]
                ) { BreadcrumbInteractive() }
            }
            Section(title = "API reference") {
                PropsTable(props = BREADCRUMB, caption = "Breadcrumb")
                PropsTable(props = LIST, caption = "BreadcrumbList")
                PropsTable(props = ITEM, caption = "BreadcrumbItem")
                PropsTable(props = LINK, caption = "BreadcrumbLink")
                PropsTable(props = PAGE_PART, caption = "BreadcrumbPage")
                PropsTable(props = SEPARATOR, caption = "BreadcrumbSeparator")
                PropsTable(props = ELLIPSIS, caption = "BreadcrumbEllipsis")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The trail is a `Navigation` region containing a `List`. Separators are hidden from assistive technology, the ellipsis is announced by its `label`, and `BreadcrumbPage` is announced as the current page.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Breadcrumb {
        BreadcrumbList {
            BreadcrumbItem {
                BreadcrumbLink(on:click = move |_| navigate("/")) {"Home"}
            }
            BreadcrumbSeparator()
            BreadcrumbItem { BreadcrumbPage {"Settings"} }
        }
    }
}"#;
