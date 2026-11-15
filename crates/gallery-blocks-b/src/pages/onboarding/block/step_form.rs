use gallery_kit::icons::LucideProps;
use zgui::prelude::*;
use zgui::{component, view};

use super::account_step::AccountStepProps;
use super::data::Step;
use super::invite_step::InviteStepProps;
use super::preferences_step::PreferencesStepProps;
use super::wizard::Wizard;
use super::workspace_step::WorkspaceStepProps;

/// The heading and the form of one step. All four stay mounted in one cell; the open one is
/// shown, the ones before it wait to the left and the ones after it to the right, so moving on
/// slides the next form in from the side it comes from.
#[component]
pub fn StepForm(wizard: Wizard, step: Step) -> impl IntoView {
    let form = match step {
        Step::Account => AnyView::new(view! { AccountStep(wizard = wizard) }),
        Step::Workspace => AnyView::new(view! { WorkspaceStep(wizard = wizard) }),
        Step::Invite => AnyView::new(view! { InviteStep(wizard = wizard) }),
        Step::Preferences => AnyView::new(view! { PreferencesStep(wizard = wizard) }),
    };
    let place = move || {
        let at = wizard.step.get().index();
        let place = match step.index() {
            i if i < at => "before",
            i if i == at => "current",
            _ => "after",
        };
        Some(place.to_owned())
    };

    view! {
        column(class = "onboarding-form", attr:data-place = place) {
            row(class = "onboarding-form__head") {
                box(class = "onboarding-form__icon") { Lucide(icon = step.icon()) }
                column {
                    text(class = "onboarding-form__heading") {{step.heading()}}
                    text(class = "onboarding-form__lead") {{step.lead()}}
                }
            }
            {form}
        }
    }
}
