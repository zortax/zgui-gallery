use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Step;
use super::wizard::Wizard;

/// Back and Continue. On the last step Continue finishes the setup.
///
/// Skip is always there and only shows on the team step, and "Continue" and "Finish setup" share
/// one cell, so the buttons keep their places and widths on every step.
#[component]
pub fn WizardFooter(wizard: Wizard) -> impl IntoView {
    let first = Signal::derive_local(move || wizard.step.get() == Step::Account);
    let last = move || wizard.step.get() == Step::Preferences;
    let skippable = Signal::derive_local(move || wizard.step.get() == Step::Invite);

    view! {
        row(class = "onboarding-footer") {
            Button(
                variant = ButtonVariant::Ghost,
                disabled = first,
                on:click = move |_| wizard.back()
            ) {
                Lucide(icon = lucide::ARROW_LEFT)
                "Back"
            }
            spacer()
            Button(
                variant = ButtonVariant::Ghost,
                disabled = Signal::derive_local(move || !skippable.get()),
                class = "onboarding-footer__skip",
                attr:data-shown = move || skippable.get().then(|| "true".to_owned()),
                on:click = move |_| wizard.step.set(Step::Preferences)
            ) {"Skip for now"}
            Button(
                class = "onboarding-footer__next",
                attr:data-last = move || last().then(|| "true".to_owned()),
                on:click = move |_| wizard.next()
            ) {
                stack(class = "onboarding-footer__label") {
                    text(class = "onboarding-footer__continue") {"Continue"}
                    text(class = "onboarding-footer__finish") {"Finish setup"}
                }
                Lucide(icon = lucide::ARROW_RIGHT)
            }
        }
    }
}
