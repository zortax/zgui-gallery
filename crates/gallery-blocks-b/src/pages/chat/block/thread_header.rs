use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::contact_avatar::ContactAvatarProps;
use super::data::Contact;

/// The buttons at the end of the header, as (label, icon).
const ACTIONS: [(&str, &str); 3] = [
    ("Call", lucide::PHONE),
    ("Video call", lucide::VIDEO),
    ("Conversation details", lucide::INFO),
];

/// The bar above a thread: who it is with, whether they are around, and the call buttons.
#[component]
pub fn ThreadHeader(contact: Contact, typing: RwSignal<bool, LocalStorage>) -> impl IntoView {
    let online = contact.online;
    let status = move || {
        if typing.get() {
            "typing…"
        } else if online {
            "Active now"
        } else {
            "Last seen 2h ago"
        }
    };

    let buttons: Vec<_> = ACTIONS
        .iter()
        .map(|&(label, icon)| {
            view! {
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::IconSm, a11y:label = label) {
                    Lucide(icon = icon)
                }
            }
            .into_view()
        })
        .collect();

    view! {
        row(class = "chat-header") {
            ContactAvatar(contact = contact.clone())
            column(class = "chat-header__who") {
                text(class = "chat-header__name") {{contact.name}}
                text(
                    class = "chat-header__status",
                    attr:data-typing = move || typing.get().then(|| "true".to_owned())
                ) {{move || status()}}
            }
            spacer()
            row(class = "chat-header__actions") {
                {buttons}
            }
        }
    }
}
