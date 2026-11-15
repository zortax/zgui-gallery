use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("notifications.css");

const MESSAGES: [(&str, &str); 3] = [
    ("Your call has been confirmed.", "1 hour ago"),
    ("You have a new message from Mei.", "1 hour ago"),
    ("Your subscription is expiring soon.", "2 hours ago"),
];

#[component]
pub fn CardNotifications() -> impl IntoView {
    install_stylesheet("example-card-notifications", CSS);
    let unread = RwSignal::new_local(MESSAGES.len());
    let push = RwSignal::new_local(true);
    let push_label = NodeRef::new();
    let summary = move || match unread.get() {
        0 => "You are all caught up.".to_owned(),
        n => format!("You have {n} unread messages."),
    };

    view! {
        Card(class = "inbox-card") {
            CardHeader {
                CardTitle {"Notifications"}
                CardDescription {{summary}}
            }
            CardContent(class = "inbox-card__content") {
                row(class = "inbox-card__setting") {
                    Lucide(icon = lucide::BELL_RING)
                    column(class = "inbox-card__setting-text") {
                        label(node_ref = push_label, class = "inbox-card__setting-title") {
                            "Push notifications"
                        }
                        text(class = "inbox-card__muted") {"Send notifications to this device."}
                    }
                    Switch(checked = push, labelled_by = push_label)
                }
                column(class = "inbox-card__list") {
                    {MESSAGES
                        .iter()
                        .enumerate()
                        .map(|(index, (title, time))| {
                            view! {
                                row(class = "inbox-card__message") {
                                    box(
                                        class = "inbox-card__dot",
                                        attr:data-unread = move || {
                                            (index < unread.get()).then(|| "true".to_owned())
                                        }
                                    )
                                    column(class = "inbox-card__message-text") {
                                        text(class = "inbox-card__message-title") {{*title}}
                                        text(class = "inbox-card__muted") {{*time}}
                                    }
                                }
                            }
                            .into_view()
                        })
                        .collect::<Vec<_>>()}
                }
            }
            CardFooter {
                Button(
                    class = "inbox-card__cta",
                    disabled = Signal::derive_local(move || unread.get() == 0),
                    on:click = move |_| unread.set(0)
                ) {
                    Lucide(icon = lucide::CHECK)
                    "Mark all as read"
                }
            }
        }
    }
}
