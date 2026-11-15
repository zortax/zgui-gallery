use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{ROLES, Step};
use super::wizard::{Invite, Wizard};

/// One address and its role. The row owns nothing: the address and the role are the
/// invite's own signals, so editing it never rebuilds the list.
#[component]
pub fn InviteRow(wizard: Wizard, invite: Invite) -> impl IntoView {
    let wrong = Signal::derive_local(move || {
        wizard.showing(Step::Invite) && invite.email.with(|e| Wizard::invite_error(e).is_some())
    });
    let place = move || {
        let place = wizard
            .invites
            .with(|all| all.iter().position(|i| i.id == invite.id));
        Some(place.unwrap_or(0).to_string())
    };
    let roles = move || {
        ROLES
            .iter()
            .map(|&(value, label)| view! { SelectItem(value = value) {{label}} }.into_view())
            .collect::<Vec<_>>()
    };

    view! {
        box(class = "onboarding-invite-slot", var:--place = place) {
        row(class = "onboarding-invite") {
            InputGroup(class = "onboarding-invite__email", invalid = wrong) {
                InputGroupAddon { Lucide(icon = lucide::MAIL) }
                InputGroupInput(
                    value = invite.email,
                    placeholder = "teammate@company.com",
                    invalid = wrong,
                    a11y:label = "Teammate's email"
                )
            }
            Select(value = invite.role) {
                SelectTrigger(class = "onboarding-invite__role", label = "Role") {
                    SelectValue()
                }
                SelectContent {{roles()}}
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                a11y:label = "Remove",
                class = "onboarding-invite__remove",
                on:click = move |_| wizard.remove_invite(invite.id)
            ) {
                Lucide(icon = lucide::X)
            }
        }
        }
    }
}
