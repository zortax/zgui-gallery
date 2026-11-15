use core::time::Duration;

use zgui::prelude::*;
use zgui::view::time::TimeoutHandle;
use zgui::{component, view};

use super::composer::ComposerProps;
use super::data::{Author, Conversation, Message, REPLIES};
use super::message_list::MessageListProps;
use super::thread_header::ThreadHeaderProps;

/// The open conversation: who it is with, the messages, and the composer.
///
/// Sending appends to the conversation's messages. A moment later the other side starts
/// typing and then answers, which is what the timers are for.
#[component]
pub fn Thread(conversation: Conversation) -> impl IntoView {
    let messages = conversation.messages;
    let typing = conversation.typing;
    let replies = StoredValue::new_local(0_usize);
    // The window's clock, taken once while the component is built.
    let clock = StoredValue::new_local(Timers::current());
    let pending = StoredValue::new_local(None::<TimeoutHandle>);
    let after = move |delay: u64, then: Box<dyn FnOnce()>| {
        let handle = clock.with_value(|clock| {
            clock
                .as_ref()
                .map(|clock| clock.set_timeout(Duration::from_millis(delay), then))
        });
        pending.set_value(handle);
    };

    let push = move |author: Author, text: String| {
        messages.update(|messages| {
            let id = messages.iter().map(|m| m.id).max().unwrap_or(0) + 1;
            messages.push(Message {
                id,
                author,
                text,
                time: "Just now".to_owned(),
                day: "Today",
                attachment: None,
            });
        });
    };
    let answer = move || {
        typing.set(false);
        let turn = replies.get_value();
        replies.set_value(turn + 1);
        push(Author::Them, REPLIES[turn % REPLIES.len()].to_owned());
    };
    let send = move |text: String| {
        push(Author::Me, text);
        // The other side reads it, types for a moment, then answers.
        after(
            700,
            Box::new(move || {
                typing.set(true);
                after(2200, Box::new(answer));
            }),
        );
    };
    on_cleanup_local(move || typing.set(false));

    view! {
        column(class = "chat-thread") {
            ThreadHeader(contact = conversation.contact.clone(), typing = typing)
            MessageList(
                contact = conversation.contact,
                messages = messages,
                typing = typing
            )
            Composer(on_send = UnsyncCallback::new(send))
        }
    }
}
