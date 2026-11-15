use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("steps.css");

const STEPS: [&str; 5] = ["Account", "Workspace", "Invite team", "Billing", "Done"];

#[component]
pub fn ProgressSteps() -> impl IntoView {
    install_stylesheet("example-progress-steps", CSS);
    let step = RwSignal::new_local(2_usize);
    let last = STEPS.len();

    view! {
        column(class = "onboarding") {
            row(class = "onboarding__head") {
                text(class = "onboarding__title") {{move || STEPS[step.get() - 1]}}
                text(class = "onboarding__count") {
                    {move || format!("Step {} of {last}", step.get())}
                }
            }
            // `max` is the number of steps, so the value is simply the step reached.
            Progress(
                value = Signal::derive_local(move || Some(step.get() as f64)),
                max = last as f64,
                label = "Onboarding"
            )
            row(class = "onboarding__nav") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    disabled = Signal::derive_local(move || step.get() == 1),
                    on:click = move |_| step.update(|s| *s -= 1)
                ) {
                    "Back"
                }
                Button(
                    size = ButtonSize::Sm,
                    disabled = Signal::derive_local(move || step.get() == last),
                    on:click = move |_| step.update(|s| *s += 1)
                ) {
                    "Continue"
                }
            }
        }
    }
}
