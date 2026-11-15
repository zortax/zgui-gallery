//! The Profile Cards block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::profile::ProfileProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/profile.rs",
    "block/profile_card.rs",
    "block/follow_button.rs",
    "block/profile_stats.rs",
    "block/mention.rs",
    "block/person_preview.rs",
    "block/person_avatar.rs",
    "block/team_section.rs",
    "block/member_card.rs",
    "block/invite_card.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Profile Cards",
            lead = "A profile card with stats and a follow button, @mentions that preview on \
                hover, and a team grid with an invite card.",
            trail = vec!["Blocks", "Marketing"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                Profile()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "hover-card") {"Hover Card"}
                    PageLink(to = "avatar") {"Avatar"}
                    PageLink(to = "card") {"Card"}
                    PageLink(to = "badge") {"Badge"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "input-group") {"Input Group"}
                }
                Prose(text = "Each @mention is a `HoverCard` trigger inside the running text.")
            }
        }
    }
}
