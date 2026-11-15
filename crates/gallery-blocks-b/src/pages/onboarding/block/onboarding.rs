use zgui::prelude::*;
use zgui::{component, view};

use super::data::Step;
use super::done_screen::DoneScreenProps;
use super::step_form::StepFormProps;
use super::stepper::StepperProps;
use super::wizard::Wizard;
use super::wizard_footer::WizardFooterProps;

/// A four-step setup wizard with validation, and a celebration at the end.
#[component]
pub fn Onboarding() -> impl IntoView {
    install_stylesheet("block-onboarding", include_str!("block.css"));
    let wizard = Wizard::new();
    let forms = Step::ALL
        .iter()
        .map(|step| view! { StepForm(wizard = wizard, step = *step) }.into_view())
        .collect::<Vec<_>>();

    // The card and the finish share one cell of a fixed size, and every step's form is built
    // once, in one cell of the card: moving on cross-fades in place, so the stepper and the
    // footer never move, whatever the step asks for.
    view! {
        column(class = "onboarding") {
            stack(class = "onboarding__stage") {
                column(
                    class = "onboarding__card",
                    attr:data-active = move || (!wizard.done.get()).then(|| "true".to_owned())
                ) {
                    Stepper(wizard = wizard)
                    stack(class = "onboarding__steps") {{forms}}
                    WizardFooter(wizard = wizard)
                }
                DoneScreen(wizard = wizard)
            }
        }
    }
}
