use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Person;

/// Someone's initials on their colour, with a dot for whether they are around.
#[component]
pub fn PersonAvatar(
    person: Person,
    #[prop(default = AvatarSize::Md)] size: AvatarSize,
) -> impl IntoView {
    view! {
        Avatar(
            size = size,
            class = "profile-avatar",
            label = person.name.clone(),
            attr:data-tone = Some(person.tone.to_string())
        ) {
            AvatarFallback {{person.initials.clone()}}
            AvatarBadge(
                class = "profile-avatar__status",
                label = person.status.label(),
                attr:data-status = person.status.key()
            )
        }
    }
}
