use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Person;
use super::person_avatar::PersonAvatarProps;

/// One teammate: avatar and status, name and title, their role, and quick actions.
#[component]
pub fn MemberCard(person: Person) -> impl IntoView {
    let pending = person.pending;
    let name = person.name.clone();
    let role = if person.pending {
        "Invited"
    } else {
        person.role.label()
    };
    let role_key = if person.pending {
        "pending"
    } else {
        person.role.key()
    };
    let subtitle = if person.pending {
        "Waiting for them to join".to_owned()
    } else {
        format!("{} · {}", person.title, person.place)
    };

    view! {
        Card(class = "profile-member", attr:data-pending = pending.then(|| "true".to_owned())) {
            row(class = "profile-member__top") {
                PersonAvatar(person = person.clone())
                column(class = "profile-member__who") {
                    text(class = "profile-member__name") {{person.name.clone()}}
                    text(class = "profile-member__title") {{subtitle}}
                }
            }
            row(class = "profile-member__foot") {
                Badge(
                    variant = BadgeVariant::Outline,
                    class = "profile-role",
                    attr:data-role = role_key
                ) {
                    {role}
                }
                spacer()
                if move || !pending {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        a11y:label = format!("Message {}", name)
                    ) {
                        Lucide(icon = lucide::MESSAGE_SQUARE, size = IconSize::Sm)
                    }
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        a11y:label = format!("{name}'s profile")
                    ) {
                        Lucide(icon = lucide::ARROW_UP_RIGHT, size = IconSize::Sm)
                    }
                } else {
                    Button(variant = ButtonVariant::Ghost, size = ButtonSize::Xs) {"Resend"}
                }
            }
        }
    }
}
