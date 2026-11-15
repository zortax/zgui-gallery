use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Contact, Message};
use super::message_row::MessageRowProps;
use super::typing_indicator::TypingIndicatorProps;

/// One message with where it sits: under a new day heading, and first of a run of messages
/// from the same author. What comes before a message never changes, so both are fixed; what
/// comes after it does, so whether it ends its run is left to [`ends_run`].
#[derive(Clone)]
pub struct Placed {
    pub message: Message,
    pub day: Option<&'static str>,
    pub first: bool,
}

/// Whether two messages belong to one run: same author, same day.
fn same_run(a: &Message, b: &Message) -> bool {
    a.author == b.author && a.day == b.day
}

/// Whether the message `id` is the last of its run, as the thread stands now.
pub fn ends_run(messages: &[Message], id: u32) -> bool {
    let Some(at) = messages.iter().position(|m| m.id == id) else {
        return true;
    };
    messages
        .get(at + 1)
        .is_none_or(|next| !same_run(&messages[at], next))
}

/// Groups consecutive messages by author and starts a heading at every new day.
fn place(messages: &[Message]) -> Vec<Placed> {
    messages
        .iter()
        .enumerate()
        .map(|(index, message)| {
            let before = index.checked_sub(1).map(|i| &messages[i]);
            Placed {
                message: message.clone(),
                day: before
                    .is_none_or(|b| b.day != message.day)
                    .then_some(message.day),
                first: before.is_none_or(|b| !same_run(b, message)),
            }
        })
        .collect()
}

/// The scrolling thread. It keeps to the bottom whenever a message arrives.
///
/// Rows are keyed by message id alone, so an arriving message never rebuilds the one before
/// it: that one folds its time away with a transition instead. The typing indicator has a line
/// of its own under the messages that is always there and only fades in.
#[component]
pub fn MessageList(
    contact: Contact,
    messages: RwSignal<Vec<Message>, LocalStorage>,
    typing: RwSignal<bool, LocalStorage>,
) -> impl IntoView {
    let end = NodeRef::new();
    let placed = move || messages.with(|list| place(list));
    // Whenever a message arrives or the other side starts typing, bring the end marker into
    // view: at once when the thread opens, smoothly after that.
    let follow = RenderEffect::new(move |scrolled: Option<bool>| {
        messages.track();
        typing.track();
        if end.get().is_none() {
            return false;
        }
        let behavior = if scrolled == Some(true) {
            ScrollBehavior::Smooth
        } else {
            ScrollBehavior::Instant
        };
        end.scroll_to(ScrollTarget::IntoViewEnd, behavior);
        true
    });
    on_cleanup_local(move || drop(follow));
    let them = contact.clone();

    view! {
        ScrollArea(class = "chat-messages", label = "Messages") {
            column(class = "chat-messages__list") {
                for line in move || placed(), key = |p: &Placed| p.message.id {
                    MessageRow(placed = line, messages = messages, contact = contact.clone())
                }
                TypingIndicator(contact = them, typing = typing)
                box(node_ref = end, class = "chat-messages__end")
            }
        }
    }
}
