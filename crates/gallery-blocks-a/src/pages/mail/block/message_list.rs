use std::collections::BTreeSet;

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{CATEGORIES, FOLDERS, Message};
use super::mail::Mailbox;

/// The middle pane: the folder's messages, narrowed by the All / Unread tabs and the search box.
#[component]
pub fn MessageList() -> impl IntoView {
    let mailbox = Mailbox::current();
    let show = RwSignal::new_local("all".to_owned());
    let query = RwSignal::new_local(String::new());

    let title = move || {
        let folder = mailbox.folder.get();
        FOLDERS
            .iter()
            .chain(CATEGORIES)
            .find(|entry| entry.id == folder)
            .map_or("Inbox", |entry| entry.label)
    };
    // What "unread" means for this view: the messages that were unread when the folder, tab or
    // search last changed, plus any marked unread since. A message read while the Unread tab is
    // showing stays in the list until the view changes, instead of vanishing under the pointer.
    let unread_when_shown = StoredValue::new_local((String::new(), BTreeSet::<u32>::new()));
    let shown = move || {
        let folder = mailbox.folder.get();
        let needle = query.get().to_lowercase();
        let unread_only = show.get() == "unread";
        let unread_now = mailbox.unread.get();
        let view = format!("{folder}\n{}\n{needle}", show.get());
        let kept = unread_when_shown.with_value(|(seen, ids)| (*seen == view).then(|| ids.clone()));
        let mut unread = kept.unwrap_or_else(|| {
            unread_when_shown.set_value((view, unread_now.clone()));
            BTreeSet::new()
        });
        unread.extend(unread_now);
        mailbox
            .messages_in(&folder)
            .into_iter()
            .filter(|message| !unread_only || unread.contains(&message.id))
            .filter(|message| {
                needle.is_empty()
                    || message.name.to_lowercase().contains(&needle)
                    || message.subject.to_lowercase().contains(&needle)
                    || message.preview().to_lowercase().contains(&needle)
            })
            .collect::<Vec<_>>()
    };
    let empty = move || shown().is_empty();

    view! {
        column(class = "mail-list") {
            row(class = "mail-list__header") {
                text(class = "mail-list__title") {{title}}
                Tabs(value = show, label = "Show", class = "mail-list__tabs") {
                    TabsList {
                        TabsTrigger(value = "all") {"All mail"}
                        TabsTrigger(value = "unread") {"Unread"}
                    }
                }
            }
            Separator()
            box(class = "mail-list__search") {
                InputGroup {
                    InputGroupAddon { Lucide(icon = lucide::SEARCH, size = IconSize::Sm) }
                    InputGroupInput(
                        value = query,
                        placeholder = "Search",
                        a11y:label = "Search mail"
                    )
                }
            }
            ScrollArea(class = "mail-list__scroll", label = "Messages") {
                column(class = "mail-list__items") {
                    for message in move || shown(), key = |message: &&'static Message| message.id {
                        MessageRow(message = message)
                    }
                    if move || empty() {
                        text(class = "mail-list__empty") {"No messages here."}
                    } else {}
                }
            }
        }
    }
}

/// One message in the list. Keyed by id, so it stays mounted while it is read or selected.
#[component]
fn MessageRow(message: &'static Message) -> impl IntoView {
    let mailbox = Mailbox::current();
    let selected = move || mailbox.selected.get() == Some(message.id);
    let unread = move || mailbox.unread.with(|unread| unread.contains(&message.id));

    view! {
        control(
            class = "mail-item",
            tabindex = Focus::Sequential,
            attr:data-selected = move || selected().then(|| "true".to_owned()),
            attr:data-unread = move || unread().then(|| "true".to_owned()),
            on:click = move |_| mailbox.open(message.id)
        ) {
            row(class = "mail-item__top") {
                box(class = "mail-item__dot")
                text(class = "mail-item__name") {{message.name}}
                text(class = "mail-item__ago") {{message.ago}}
            }
            text(class = "mail-item__subject") {{message.subject}}
            text(class = "mail-item__preview") {{message.preview()}}
            row(class = "mail-item__labels") {
                {message
                    .labels
                    .iter()
                    .map(|label| {
                        let variant = if *label == "work" {
                            BadgeVariant::Default
                        } else {
                            BadgeVariant::Outline
                        };
                        view! { Badge(variant = variant) {{*label}} }.into_view()
                    })
                    .collect::<Vec<_>>()}
            }
        }
    }
}
