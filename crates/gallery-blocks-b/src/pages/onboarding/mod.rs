//! The Onboarding Wizard block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::onboarding::OnboardingProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/onboarding.rs",
    "block/wizard.rs",
    "block/stepper.rs",
    "block/step_marker.rs",
    "block/step_form.rs",
    "block/account_step.rs",
    "block/password_meter.rs",
    "block/workspace_step.rs",
    "block/invite_step.rs",
    "block/invite_row.rs",
    "block/preferences_step.rs",
    "block/field_problem.rs",
    "block/wizard_footer.rs",
    "block/done_screen.rs",
    "block/confetti.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Onboarding Wizard",
            lead = "A four-step setup wizard with a stepper, validation and a finish screen.",
            trail = vec!["Blocks", "Forms"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                Onboarding()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "field") {"Field"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "progress") {"Progress"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "switch") {"Switch"}
                }
                Prose(text = "Validation messages are derived from the current values and only \
                    shown once **Continue** has been pressed on that step.")
            }
        }
    }
}
