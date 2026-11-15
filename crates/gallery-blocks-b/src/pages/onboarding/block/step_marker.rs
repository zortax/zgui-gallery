use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::Step;
use super::wizard::Wizard;

/// One step of the stepper: a circle with its number, or a tick once it is done, and its
/// name. A step already done can be pressed to go back to it.
#[component]
pub fn StepMarker(wizard: Wizard, step: Step) -> impl IntoView {
    let state = move || {
        let at = wizard.step.get().index();
        match step.index() {
            i if i < at => "done",
            i if i == at => "current",
            _ => "upcoming",
        }
    };
    let done = move || state() == "done";

    view! {
        control(
            class = "onboarding-marker",
            attr:data-state = move || Some(state().to_owned()),
            tabindex = Focus::Sequential,
            a11y:role = {Role::ListItem},
            a11y:label = format!("Step {}: {}", step.index() + 1, step.title()),
            on:click = move |_| wizard.go_to(step)
        ) {
            box(class = "onboarding-marker__dot") {
                if move || done() {
                    Lucide(icon = lucide::CHECK, size = IconSize::Sm)
                } else {
                    text {{(step.index() + 1).to_string()}}
                }
            }
            text(class = "onboarding-marker__title") {{step.title()}}
            box(class = "onboarding-marker__line")
        }
    }
}
