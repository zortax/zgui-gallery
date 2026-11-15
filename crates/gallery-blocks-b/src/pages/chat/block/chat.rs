use zgui::prelude::*;
use zgui::{component, view};

use super::conversation_list::ConversationListProps;
use super::data::{self, Conversation};
use super::thread::ThreadProps;

/// A two-pane messenger: conversations on the left, the open thread on the right.
#[component]
pub fn Chat() -> impl IntoView {
    install_stylesheet("block-chat", include_str!("block.css"));

    let conversations = StoredValue::new_local(data::conversations());
    let active = RwSignal::new_local(1_u32);
    // The open conversation, as a list of at most one: keyed by id, so choosing another
    // conversation builds a fresh thread and the old one is disposed with its timers.
    let open = move || -> Vec<Conversation> {
        let id = active.get();
        conversations.with_value(|all| all.iter().filter(|c| c.id == id).cloned().collect())
    };

    view! {
        row(class = "chat") {
            ConversationList(conversations = conversations.get_value(), active = active)
            for conversation in move || open(), key = |c: &Conversation| c.id {
                Thread(conversation = conversation)
            }
        }
    }
}
