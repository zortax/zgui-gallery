//! The Badge page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::counts::BadgeCountsProps;
use examples::custom::BadgeCustomProps;
use examples::demo::BadgeDemoProps;
use examples::icons::BadgeWithIconsProps;
use examples::removable::BadgeRemovableProps;
use examples::status::BadgeStatusProps;
use examples::table::BadgeInTableProps;
use examples::variants::BadgeVariantsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "variant",
        "BadgeVariant",
        "Default",
        "The visual style: Default, Secondary, Destructive, Success, Warning, Outline, Ghost or Link."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the badge's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes and listeners, for example a11y:label or a11y:role."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The text, and any icon or spinner beside it."
    ),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Badge",
            lead = "Displays a badge or a component that looks like a badge.",
            trail = vec!["Components", "Display"],
            crates = vec!["zgui-ui::badge"]
        ) {
            Example(files = sources!["examples/demo.rs"]) { BadgeDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Variants", description = "All eight variants.", files = sources!["examples/variants.rs"]) {
                    BadgeVariants()
                }
                Example(title = "With icons", description = "An icon before or after the text.", files = sources!["examples/icons.rs"]) {
                    BadgeWithIcons()
                }
                Example(title = "Counts", description = "Unread counts in navigation rows.", files = sources!["examples/counts.rs", "examples/counts.css"]) {
                    BadgeCounts()
                }
                Example(title = "Status", description = "Status badges with a dot or a spinner.", files = sources!["examples/status.rs", "examples/status.css"]) {
                    BadgeStatus()
                }
                Example(title = "Removable filters", description = "Filter badges with a remove button.", files = sources!["examples/removable.rs", "examples/removable.css"]) {
                    BadgeRemovable()
                }
                Example(title = "In a table", description = "Badges in a deployments table.", files = sources!["examples/table.rs", "examples/table.css"]) {
                    BadgeInTable()
                }
                Example(title = "Custom colours", description = "Labels tinted from the theme's chart palette with `color-mix`.", files = sources!["examples/custom.rs", "examples/custom.css"]) {
                    BadgeCustom()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "Badge")
            }
            Section(title = "Accessibility") {
                Prose(text = "A badge is not focusable and has no role; only its text is announced. For a bare count, add a label such as `a11y:label = \"12 unread messages\"`. Don't rely on colour alone to convey status.")
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Badge(variant = BadgeVariant::Secondary) {"Beta"}
}"#;
