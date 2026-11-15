use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::attachment::AttachmentViewProps;
use super::contact_avatar::ContactAvatarProps;
use super::data::{Author, Contact, Message};
use super::message_list::{Placed, ends_run};

/// One bubble, with the day heading above it when a new day starts, the avatar beside the last
/// bubble of a run and the time under it. When another bubble joins the run, the avatar fades
/// and the time folds away with a transition rather than the row being rebuilt.
#[component]
pub fn MessageRow(
    placed: Placed,
    messages: RwSignal<Vec<Message>, LocalStorage>,
    contact: Contact,
) -> impl IntoView {
    let Placed {
        message,
        day,
        first,
    } = placed;
    let id = message.id;
    let last = Signal::derive_local(move || messages.with(|all| ends_run(all, id)));
    let mine = message.author == Author::Me;
    let side = if mine { "me" } else { "them" };

    let heading = day.map(|day| {
        view! {
            row(class = "chat-day") {
                Separator(class = "chat-day__rule")
                text(class = "chat-day__label") {{day}}
                Separator(class = "chat-day__rule")
            }
        }
        .into_view()
    });
    let ends = move || last.get().then(|| "true".to_owned());
    // Their avatar sits beside the last bubble of a run; the others keep its room.
    let avatar = (!mine).then(|| {
        view! {
            box(class = "chat-msg__avatar") {
                ContactAvatar(contact = contact, size = AvatarSize::Sm)
            }
        }
        .into_view()
    });
    let read = mine.then(|| view! { Lucide(icon = lucide::CHECK_CHECK, size = IconSize::Sm) });
    let stamp = view! {
        box(class = "chat-msg__meta-slot", attr:data-shown = ends) {
            box(class = "chat-msg__fold") {
                row(class = "chat-msg__meta", attr:data-side = side) {
                    text {{message.time.clone()}}
                    {read.map(IntoView::into_view)}
                }
            }
        }
    };
    let attachment = message.attachment.clone().map(|attachment| {
        view! { AttachmentView(attachment = attachment, mine = mine) }.into_view()
    });

    view! {
        column(class = "chat-msg-row") {
            {heading}
            row(
                class = "chat-msg",
                attr:data-side = side,
                attr:data-first = first.then(|| "true".to_owned()),
                attr:data-last = ends
            ) {
                {avatar}
                column(class = "chat-msg__stack") {
                    box(class = "chat-bubble") {
                        text(class = "chat-bubble__text") {{message.text.clone()}}
                    }
                    {attachment}
                }
            }
            {stamp}
        }
    }
}
