use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Contact;

/// A contact's initials on their colour, with a dot while they are online.
#[component]
pub fn ContactAvatar(
    contact: Contact,
    #[prop(default = AvatarSize::Md)] size: AvatarSize,
) -> impl IntoView {
    let online = contact
        .online
        .then(|| view! { AvatarBadge(label = "Online") }.into_view());

    view! {
        Avatar(
            size = size,
            class = "chat-avatar",
            label = contact.name,
            attr:data-tone = contact.tone.to_string()
        ) {
            AvatarFallback {{contact.initials}}
            {online}
        }
    }
}
