//! The Skeleton page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::card::SkeletonCardProps;
use examples::dashboard::SkeletonDashboardProps;
use examples::demo::SkeletonDemoProps;
use examples::list::SkeletonListProps;
use examples::loading::SkeletonLoadingProps;
use examples::text::SkeletonTextProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the skeleton's own. Set the size and radius here."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes, for example style:width and style:height."
    ),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Skeleton",
            lead = "Use to show a placeholder while content is loading.",
            trail = vec!["Components", "Feedback"],
            crates = vec!["zgui-ui::skeleton"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/skeleton.css"]) { SkeletonDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "There is no size prop. Give the skeleton the width and height of the content it replaces, inline or with a class.")
            }
            Section(title = "Examples") {
                Example(title = "Card", description = "A card with a cover image.", files = sources!["examples/card.rs", "examples/skeleton.css"]) {
                    SkeletonCard()
                }
                Example(title = "Text", description = "Lines of varying length for a paragraph.", files = sources!["examples/text.rs", "examples/text.css"]) {
                    SkeletonText()
                }
                Example(title = "List", description = "List rows with an avatar, text and a status pill.", files = sources!["examples/list.rs", "examples/list.css"]) {
                    SkeletonList()
                }
                Example(title = "Swapping in content", description = "Press Reload. The skeleton matches the size of the loaded content.", files = sources!["examples/loading.rs", "examples/loading.css"]) {
                    SkeletonLoading()
                }
                Example(title = "Dashboard", description = "Stat cards and a bar chart.", files = sources!["examples/dashboard.rs", "examples/dashboard.css"]) {
                    SkeletonDashboard()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "Skeleton")
            }
            Section(title = "Accessibility") {
                Prose(text = "A skeleton marks its region as busy. Name the region with `a11y:label` on the container.")
                Callout(kind = CalloutKind::Tip, title = "Skeleton, spinner or progress?") {
                    Prose(text = "Use a skeleton when you know the layout of the content, a spinner for a short wait, and a progress bar when you know how much work is done.")
                    row(class = "doc-row") {
                        PageLink(to = "spinner") {"Spinner"}
                        PageLink(to = "progress") {"Progress"}
                    }
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Skeleton(style:width = "200px", style:height = "16px")
}"#;
