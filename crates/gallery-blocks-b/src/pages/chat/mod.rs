//! The Chat block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::chat::ChatProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/chat.rs",
    "block/conversation_list.rs",
    "block/conversation_row.rs",
    "block/contact_avatar.rs",
    "block/thread.rs",
    "block/thread_header.rs",
    "block/message_list.rs",
    "block/message_row.rs",
    "block/attachment.rs",
    "block/typing_indicator.rs",
    "block/composer.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Chat",
            lead = "A messenger with a searchable conversation list, grouped message bubbles, \
                attachments, a typing indicator and a composer.",
            trail = vec!["Blocks", "Application"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "720px") {
                Chat()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "avatar") {"Avatar"}
                    PageLink(to = "badge") {"Badge"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "scroll-area") {"Scroll Area"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "separator") {"Separator"}
                }
            }
        }
    }
}
