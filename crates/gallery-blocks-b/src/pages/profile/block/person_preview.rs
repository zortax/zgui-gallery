use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Person, compact};
use super::person_avatar::PersonAvatarProps;

/// The small card a mention opens: who they are, where, and how many follow them.
#[component]
pub fn PersonPreview(person: Person) -> impl IntoView {
    view! {
        column(class = "profile-preview__body") {
            row(class = "profile-preview__head") {
                PersonAvatar(person = person.clone(), size = AvatarSize::Lg)
                column(class = "profile-preview__who") {
                    text(class = "profile-preview__name") {{person.name.clone()}}
                    text(class = "profile-preview__handle") {{format!("@{}", person.handle)}}
                }
            }
            text(class = "profile-preview__title") {{format!("{} at Acme Studio", person.title)}}
            row(class = "profile-preview__facts") {
                row(class = "profile-preview__fact") {
                    Lucide(icon = lucide::MAP_PIN, size = IconSize::Sm)
                    text {{person.place}}
                }
                row(class = "profile-preview__fact") {
                    Lucide(icon = lucide::USERS, size = IconSize::Sm)
                    text {{format!("{} followers", compact(person.followers))}}
                }
            }
        }
    }
}
