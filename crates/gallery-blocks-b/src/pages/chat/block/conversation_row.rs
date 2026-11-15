use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::contact_avatar::ContactAvatarProps;
use super::data::{Author, Conversation};

/// One conversation in the list: avatar, name, the newest message and what is unread. The
/// unread count keeps its place when there is nothing new and only fades, so reading a
/// conversation changes neither the row's height nor where its preview ends.
#[component]
pub fn ConversationRow(
    conversation: Conversation,
    active: RwSignal<u32, LocalStorage>,
) -> impl IntoView {
    let id = conversation.id;
    let contact = conversation.contact.clone();
    let unread = conversation.unread;
    let typing = conversation.typing;
    let last = StoredValue::new_local(conversation);
    let preview = move || {
        let Some(message) = last.with_value(|c| c.last()) else {
            return String::new();
        };
        match message.author {
            Author::Me => format!("You: {}", message.text),
            Author::Them => message.text,
        }
    };
    let time = move || {
        last.with_value(|c| c.last())
            .map(|m| m.time)
            .unwrap_or_default()
    };
    let open = move || {
        active.set(id);
        unread.set(0);
    };

    view! {
        control(
            class = "chat-row",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Button},
            a11y:label = contact.name,
            a11y:selected = move || active.get() == id,
            attr:data-active = move || (active.get() == id).then(|| "true".to_owned()),
            attr:data-unread = move || (unread.get() > 0).then(|| "true".to_owned()),
            on:click = move |_| open()
        ) {
            ContactAvatar(contact = contact.clone())
            column(class = "chat-row__body") {
                row(class = "chat-row__top") {
                    text(class = "chat-row__name") {{contact.name}}
                    text(class = "chat-row__time") {{move || time()}}
                }
                row(class = "chat-row__bottom") {
                    if move || typing.get() {
                        text(class = "chat-row__typing") {"typing…"}
                    } else {
                        text(class = "chat-row__preview") {{move || preview()}}
                    }
                    Badge(
                        class = "chat-row__unread",
                        attr:data-none = move || (unread.get() == 0).then(|| "true".to_owned())
                    ) {
                        {move || unread.get().to_string()}
                    }
                }
            }
        }
    }
}
