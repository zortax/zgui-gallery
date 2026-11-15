use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Person;

/// Someone's initials on their colour.
#[component]
pub fn PersonAvatar(person: Person) -> impl IntoView {
    view! {
        Avatar(
            size = AvatarSize::Sm,
            class = "kanban-avatar",
            label = person.name,
            attr:data-tone = Some(person.tone.to_string())
        ) {
            AvatarFallback {{person.initials}}
        }
    }
}
