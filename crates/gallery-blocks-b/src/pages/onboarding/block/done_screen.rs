use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::confetti::ConfettiProps;
use super::data::slugify;
use super::wizard::Wizard;

/// The end of the wizard: a burst of confetti, what was set up, and where to go next.
///
/// It shares the card's cell and fades in over it. The confetti is mounted only once the setup
/// is finished, so it falls each time; it is an overlay and takes no room.
#[component]
pub fn DoneScreen(wizard: Wizard) -> impl IntoView {
    let first_name = move || {
        wizard
            .name
            .with(|n| n.split_whitespace().next().unwrap_or("").to_owned())
    };
    let title = move || format!("You're all set, {}!", first_name());
    let workspace = move || wizard.workspace.get();
    let address = move || format!("zgui.app/{}", wizard.workspace.with(|w| slugify(w)));
    let digest = move || {
        if wizard.digest.get() {
            "Weekly digest on"
        } else {
            "Digest off"
        }
    };
    let invites = move || match wizard.invites_to_send() {
        0 => "No invites yet".to_owned(),
        1 => "1 invite sent".to_owned(),
        n => format!("{n} invites sent"),
    };

    view! {
        column(
            class = "onboarding-done",
            attr:data-active = move || wizard.done.get().then(|| "true".to_owned())
        ) {
            if move || wizard.done.get() {
                Confetti()
            } else {}
            box(class = "onboarding-done__badge") {
                Lucide(icon = lucide::PARTY_POPPER, size = IconSize::Lg)
            }
            text(class = "onboarding-done__title") {{move || title()}}
            text(class = "onboarding-done__lead") {
                {move || format!("{} is ready. Here's what we set up.", workspace())}
            }
            row(class = "onboarding-done__facts") {
                Badge(variant = BadgeVariant::Secondary) {
                    Lucide(icon = lucide::BUILDING_2, size = IconSize::Sm)
                    text {{move || address()}}
                }
                Badge(variant = BadgeVariant::Secondary) {
                    Lucide(icon = lucide::MAIL, size = IconSize::Sm)
                    text {{move || invites()}}
                }
                Badge(variant = BadgeVariant::Secondary) {
                    Lucide(icon = lucide::BELL, size = IconSize::Sm)
                    text {{move || digest()}}
                }
            }
            row(class = "onboarding-done__actions") {
                Button(
                    variant = ButtonVariant::Outline,
                    class = "onboarding-done__review",
                    on:click = move |_| wizard.restart()
                ) {
                    "Review answers"
                }
                Button {
                    text {"Open my workspace"}
                    Lucide(icon = lucide::ARROW_RIGHT)
                }
            }
        }
    }
}
