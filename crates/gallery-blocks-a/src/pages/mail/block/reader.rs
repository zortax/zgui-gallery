use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::data::{MESSAGES, Message};
use super::mail::Mailbox;

/// The right pane: a toolbar, the selected message and a reply box.
///
/// The message part is keyed by the selected id, so choosing another message rebuilds it and
/// the reply box starts empty for every conversation.
#[component]
pub fn Reader() -> impl IntoView {
    let mailbox = Mailbox::current();
    let message = move || {
        mailbox
            .selected
            .get()
            .and_then(|id| MESSAGES.iter().find(|message| message.id == id))
    };
    let shown = move || message().into_iter().collect::<Vec<_>>();

    view! {
        column(class = "mail-reader") {
            Toolbar()
            Separator()
            for message in move || shown(), key = |message: &&'static Message| message.id {
                Conversation(message = message)
            }
            if move || message().is_none() {
                Empty(class = "mail-reader__empty") {
                    EmptyHeader {
                        EmptyMedia(variant = EmptyMediaVariant::Icon) {
                            Lucide(icon = lucide::MAIL_OPEN)
                        }
                        EmptyTitle {"No message selected"}
                        EmptyDescription {"Choose a message from the list to read it here."}
                    }
                }
            } else {}
        }
    }
}

/// Archive, junk, trash, snooze, reply and the overflow menu, acting on the selected message.
#[component]
fn Toolbar() -> impl IntoView {
    let mailbox = Mailbox::current();
    let toasts = use_toaster();
    let none = Signal::derive_local(move || mailbox.selected.get().is_none());
    let move_to = move |folder: &'static str, done: &'static str| {
        if let Some(id) = mailbox.selected.get_untracked() {
            mailbox.move_to(id, folder);
            if let Some(toasts) = toasts {
                toasts.push(Toast::new(done).action("Undo", move || {
                    mailbox.moved.update(|moved| {
                        moved.remove(&id);
                    });
                    mailbox.selected.set(Some(id));
                }));
            }
        }
    };

    view! {
        row(class = "mail-toolbar") {
            ToolButton(
                icon = lucide::ARCHIVE,
                label = "Archive",
                disabled = none,
                on:click = move |_| move_to("archive", "Conversation archived")
            )
            ToolButton(
                icon = lucide::ARCHIVE_X,
                label = "Move to junk",
                disabled = none,
                on:click = move |_| move_to("junk", "Moved to junk")
            )
            ToolButton(
                icon = lucide::TRASH_2,
                label = "Move to trash",
                disabled = none,
                on:click = move |_| move_to("trash", "Moved to trash")
            )
            Separator(orientation = SeparatorOrientation::Vertical, class = "mail-toolbar__rule")
            Popover {
                PopoverTrigger(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "Snooze"
                ) {
                    Lucide(icon = lucide::CLOCK, size = IconSize::Sm)
                }
                PopoverContent(
                    placement = Placement::new(Side::Bottom, Align::Start),
                    class = "mail-snooze"
                ) {
                    PopoverHeader {
                        PopoverTitle {"Snooze until"}
                        PopoverDescription {"The message comes back to the top of the inbox."}
                    }
                    column(class = "mail-snooze__options") {
                        SnoozeOption(label = "Later today", when = "6:00 PM")
                        SnoozeOption(label = "Tomorrow", when = "Fri, 8:00 AM")
                        SnoozeOption(label = "This weekend", when = "Sat, 9:00 AM")
                        SnoozeOption(label = "Next week", when = "Mon, 8:00 AM")
                    }
                }
            }
            spacer()
            ToolButton(icon = lucide::REPLY, label = "Reply", disabled = none)
            ToolButton(icon = lucide::REPLY_ALL, label = "Reply all", disabled = none)
            ToolButton(icon = lucide::FORWARD, label = "Forward", disabled = none)
            Separator(orientation = SeparatorOrientation::Vertical, class = "mail-toolbar__rule")
            DropdownMenu {
                DropdownMenuTrigger(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "More"
                ) {
                    Lucide(icon = lucide::ELLIPSIS_VERTICAL, size = IconSize::Sm)
                }
                DropdownMenuContent(placement = Placement::new(Side::Bottom, Align::End)) {
                    MenuItem(on_select = zgui::reactive::UnsyncCallback::new(move |()| {
                        if let Some(id) = mailbox.selected.get_untracked() {
                            mailbox.unread.update(|unread| {
                                unread.insert(id);
                            });
                        }
                    })) {"Mark as unread"}
                    MenuItem {"Star thread"}
                    MenuItem {"Add label"}
                    MenuItem {"Mute thread"}
                }
            }
        }
    }
}

/// An icon button with a tooltip naming what it does.
#[component]
fn ToolButton(
    icon: &'static str,
    label: &'static str,
    #[prop(into)] disabled: Signal<bool, zgui::reactive::LocalStorage>,
    #[prop(attrs)] attrs: Attrs,
) -> impl IntoView {
    view! {
        Tooltip {
            TooltipTrigger {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    disabled = disabled,
                    a11y:label = label,
                    {..attrs}
                ) {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
            }
            TooltipContent {{label}}
        }
    }
}

#[component]
fn SnoozeOption(label: &'static str, when: &'static str) -> impl IntoView {
    view! {
        PopoverClose(class = "mail-snooze__option") {
            text {{label}}
            text(class = "mail-snooze__when") {{when}}
        }
    }
}

/// The selected message and the reply box under it.
#[component]
fn Conversation(message: &'static Message) -> impl IntoView {
    let toasts = use_toaster();
    let reply = RwSignal::new_local(String::new());
    let mute = RwSignal::new_local(false);
    let empty = Signal::derive_local(move || reply.with(|text| text.trim().is_empty()));
    let send = move |_: &mut EventCx<'_, events::Click>| {
        reply.set(String::new());
        if let Some(toasts) = toasts {
            toasts.push(
                Toast::new("Reply sent")
                    .description(format!("To {}", message.name))
                    .kind(ToastKind::Success),
            );
        }
    };

    view! {
        row(class = "mail-message__header") {
            Avatar(label = message.name) { AvatarFallback {{message.initials()}} }
            column(class = "mail-message__who") {
                text(class = "mail-message__name") {{message.name}}
                text(class = "mail-message__subject") {{message.subject}}
                text(class = "mail-message__reply-to") {{format!("Reply-To: {}", message.email)}}
            }
            text(class = "mail-message__date") {{message.date}}
        }
        Separator()
        ScrollArea(class = "mail-message__scroll", label = "Message") {
            column(class = "mail-message__body") {
                {message
                    .body
                    .iter()
                    .map(|paragraph| view! { text(class = "mail-message__p") {{*paragraph}} }
                        .into_view())
                    .collect::<Vec<_>>()}
            }
        }
        Separator()
        column(class = "mail-reply") {
            Textarea(
                value = reply,
                placeholder = format!("Reply to {}…", message.name),
                label = "Reply",
                class = "mail-reply__box"
            )
            row(class = "mail-reply__actions") {
                row(class = "mail-reply__mute") {
                    Switch(checked = mute, size = SwitchSize::Sm, a11y:label = "Mute this thread")
                    text {"Mute this thread"}
                }
                Button(
                    size = ButtonSize::Sm,
                    disabled = empty,
                    on:click = send
                ) {
                    Lucide(icon = lucide::SEND, size = IconSize::Sm)
                    text {"Send"}
                }
            }
        }
    }
}
