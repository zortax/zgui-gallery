use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::invite_row::InviteRowProps;
use super::wizard::{Invite, Wizard};

/// Up to six addresses, each with a role, and a link to share instead.
///
/// The rows live in a region of their own that keeps its scrollbar, so the button and the link
/// under it stay where they are however many rows there are. Each row sits in a slot of one
/// height, placed by `translateY`: removing a row slides the ones under it up.
#[component]
pub fn InviteStep(wizard: Wizard) -> impl IntoView {
    let full = Signal::derive_local(move || wizard.invites.with(Vec::len) >= 6);
    let rows = move || Some(wizard.invites.with(Vec::len).to_string());

    view! {
        column(class = "onboarding-invites") {
            column(class = "onboarding-invites__scroll") {
                box(class = "onboarding-invites__rows", var:--rows = rows) {
                    for invite in move || wizard.invites.get(), key = |i: &Invite| i.id {
                        InviteRow(wizard = wizard, invite = invite)
                    }
                }
            }
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                disabled = full,
                class = "onboarding-invites__add",
                on:click = move |_| wizard.add_invite("")
            ) {
                Lucide(icon = lucide::PLUS)
                "Add another"
            }
            Item(variant = ItemVariant::Muted, class = "onboarding-link") {
                ItemMedia(variant = ItemMediaVariant::Icon) { Lucide(icon = lucide::LINK) }
                ItemContent {
                    ItemTitle {"Or share an invite link"}
                    ItemDescription {"zgui.app/join/8f3k-29dq · expires in 7 days"}
                }
                ItemActions {
                    Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                        Lucide(icon = lucide::COPY)
                        "Copy"
                    }
                }
            }
        }
    }
}
