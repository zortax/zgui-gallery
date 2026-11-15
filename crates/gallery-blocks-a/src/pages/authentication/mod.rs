//! The Authentication block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::auth::AuthBlockProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Authentication",
            lead = "Sign in and sign up with validation, single sign-on buttons, a password \
                strength meter and a one-time code step.",
            trail = vec!["Blocks", "Forms"],
            wide = true
        ) {
            Example(
                files = sources![
                    "block/auth.rs",
                    "block/sign_in.rs",
                    "block/sign_up.rs",
                    "block/verify.rs",
                    "block/field_input.rs",
                    "block/field_hint.rs",
                    "block/busy_label.rs",
                    "block/password.rs",
                    "block/strength.rs",
                    "block/social.rs",
                    "block/block.css",
                ],
                center = false,
                padded = false,
                height = "760px"
            ) {
                AuthBlock()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "form") {"Form"}
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "input-otp") {"Input OTP"}
                    PageLink(to = "progress") {"Progress"}
                    PageLink(to = "checkbox") {"Checkbox"}
                    PageLink(to = "button") {"Button"}
                }
                Prose(text = "`secure` on `InputGroupInput` masks the password; the eye button \
                    turns it off.")
            }
        }
    }
}
