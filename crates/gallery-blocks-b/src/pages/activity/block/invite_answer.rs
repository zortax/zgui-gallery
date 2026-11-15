use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Accept and Decline, then what was decided. Both share one cell, so answering does not
/// make the entry shorter.
#[component]
pub fn InviteAnswer(answer: RwSignal<Option<bool>, LocalStorage>) -> impl IntoView {
    let outcome = move || match answer.get() {
        Some(true) => "You joined Research Guild",
        _ => "Invitation declined",
    };

    let answered = move || answer.get().is_some().then(|| "true".to_owned());

    view! {
        stack(class = "activity-invite", attr:data-answered = answered) {
            row(class = "activity-invite__ask") {
                Button(size = ButtonSize::Sm, on:click:stop = move |_| answer.set(Some(true))) {
                    "Accept"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click:stop = move |_| answer.set(Some(false))
                ) {
                    "Decline"
                }
            }
            row(class = "activity-invite__done") {
                Lucide(icon = lucide::CHECK, size = IconSize::Sm)
                text {{move || outcome()}}
            }
        }
    }
}
