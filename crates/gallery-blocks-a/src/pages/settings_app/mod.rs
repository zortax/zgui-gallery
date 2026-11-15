//! The Settings App block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::settings::SettingsBlockProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Settings App",
            lead = "Profile, account, notification and appearance pages and a danger zone, backed \
                by one store.",
            trail = vec!["Blocks", "Forms"],
            wide = true
        ) {
            Example(
                files = sources![
                    "block/settings.rs",
                    "block/profile.rs",
                    "block/account.rs",
                    "block/notifications.rs",
                    "block/appearance.rs",
                    "block/danger.rs",
                    "block/prefs.rs",
                    "block/block.css",
                ],
                center = false,
                padded = false,
                height = "720px"
            ) {
                SettingsBlock()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "settings") {"Settings"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "radio-group") {"Radio Group"}
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "textarea") {"Textarea"}
                    PageLink(to = "alert-dialog") {"Alert Dialog"}
                    PageLink(to = "avatar") {"Avatar"}
                }
                Prose(text = "A pane is rebuilt each time it is shown, so all preferences live in \
                    one `Store<Preferences>` above the panes.")
            }
        }
    }
}
