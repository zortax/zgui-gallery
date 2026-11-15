//! The Mail Client block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::mail::MailBlockProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Mail Client",
            lead = "Three resizable panes: folders with unread counts, a searchable message list \
                and a reader with actions and a reply box.",
            trail = vec!["Blocks", "Application"],
            wide = true
        ) {
            Example(
                files = sources![
                    "block/mail.rs",
                    "block/folders.rs",
                    "block/message_list.rs",
                    "block/reader.rs",
                    "block/data.rs",
                    "block/block.css",
                ],
                center = false,
                padded = false,
                height = "720px"
            ) {
                MailBlock()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "resizable") {"Resizable"}
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "scroll-area") {"Scroll Area"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "textarea") {"Textarea"}
                    PageLink(to = "toast") {"Toast"}
                }
            }
        }
    }
}
