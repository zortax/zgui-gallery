use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Step;
use super::step_marker::StepMarkerProps;
use super::wizard::Wizard;

/// The numbered steps across the top, joined by lines, with the progress under them.
#[component]
pub fn Stepper(wizard: Wizard) -> impl IntoView {
    let progress = Signal::derive_local(move || {
        let at = wizard.step.get().index() as f64;
        Some((at + 1.0) / Step::ALL.len() as f64 * 100.0)
    });
    let count = move || {
        format!(
            "Step {} of {}",
            wizard.step.get().index() + 1,
            Step::ALL.len()
        )
    };
    let markers = Step::ALL
        .iter()
        .map(|step| view! { StepMarker(wizard = wizard, step = *step) }.into_view())
        .collect::<Vec<_>>();

    view! {
        column(class = "onboarding-stepper") {
            row(class = "onboarding-stepper__steps", a11y:role = {Role::List}) {{markers}}
            row(class = "onboarding-stepper__progress") {
                Progress(value = progress, label = "Setup progress")
                text(class = "onboarding-stepper__count") {
                    {move || count()}
                }
            }
        }
    }
}
