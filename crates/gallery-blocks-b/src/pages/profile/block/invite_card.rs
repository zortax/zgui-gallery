use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Person, Role, Status, initials};

/// Whether `text` looks like an email address.
fn is_email(text: &str) -> bool {
    text.split_once('@')
        .is_some_and(|(name, domain)| !name.is_empty() && domain.contains('.'))
}

/// A card that invites someone by email. The invite joins the grid as a pending member.
#[component]
pub fn InviteCard(team: RwSignal<Vec<Person>, LocalStorage>) -> impl IntoView {
    let email = RwSignal::new_local(String::new());
    let invalid = Signal::derive_local(move || email.with(|e| !e.is_empty() && !is_email(e)));
    let blocked = Signal::derive_local(move || !email.with(|e| is_email(e)));
    let invite = move || {
        let address = email.get_untracked().trim().to_owned();
        if !is_email(&address) {
            return;
        }
        let name = address
            .split('@')
            .next()
            .unwrap_or_default()
            .replace(['.', '_'], " ");
        team.update(|team| {
            let id = team.iter().map(|p| p.id).max().unwrap_or(0) + 1;
            team.push(Person {
                id,
                initials: initials(&name),
                name: address.clone(),
                handle: name,
                tone: (id % 5 + 1) as u8,
                title: "",
                place: "",
                role: Role::Member,
                status: Status::Offline,
                followers: 0,
                pending: true,
            });
        });
        email.set(String::new());
    };

    view! {
        column(class = "profile-invite") {
            box(class = "profile-invite__icon") { Lucide(icon = lucide::USER_PLUS) }
            text(class = "profile-invite__title") {"Invite a teammate"}
            text(class = "profile-invite__lead") {"They'll join as a member."}
            InputGroup(class = "profile-invite__field", invalid = invalid) {
                InputGroupInput(
                    value = email,
                    placeholder = "name@company.com",
                    invalid = invalid,
                    a11y:label = "Email to invite",
                    on:key_down = move |ev| {
                        if ev.key == Key::Named(NamedKey::Enter) {
                            ev.prevent_default();
                            invite();
                        }
                    }
                )
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupButton(
                        variant = ButtonVariant::Default,
                        size = InputGroupButtonSize::Sm,
                        disabled = blocked,
                        on:click = move |_| invite()
                    ) {"Invite"}
                }
            }
        }
    }
}
