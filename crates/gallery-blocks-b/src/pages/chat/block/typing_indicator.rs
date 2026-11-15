use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::contact_avatar::ContactAvatarProps;
use super::data::Contact;

/// Three dots that bounce in turn while the other side is typing. The motion is a CSS
/// keyframe animation; each dot only differs in its delay. The row is always there, at its
/// height, and only fades in, so starting to type does not push the thread up.
#[component]
pub fn TypingIndicator(contact: Contact, typing: RwSignal<bool, LocalStorage>) -> impl IntoView {
    let label = format!("{} is typing", contact.name);

    view! {
        row(
            class = "chat-msg chat-typing",
            attr:data-side = "them",
            attr:data-typing = move || typing.get().then(|| "true".to_owned()),
            a11y:label = label
        ) {
            box(class = "chat-msg__avatar") {
                ContactAvatar(contact = contact, size = AvatarSize::Sm)
            }
            row(class = "chat-bubble chat-typing__bubble") {
                box(class = "chat-typing__dot")
                box(class = "chat-typing__dot chat-typing__dot--2")
                box(class = "chat-typing__dot chat-typing__dot--3")
            }
        }
    }
}
