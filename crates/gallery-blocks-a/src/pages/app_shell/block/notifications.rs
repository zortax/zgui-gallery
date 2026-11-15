use std::collections::BTreeSet;

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::data::{NOTIFICATIONS, Notification};

/// The bell in the top bar: an unread count, and a popover with the latest notifications.
#[component]
pub fn Notifications() -> impl IntoView {
    let unread = RwSignal::new_local(BTreeSet::from([1_u32, 2, 3]));
    let count = move || unread.with(BTreeSet::len);

    view! {
        Popover {
            PopoverTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Icon,
                class = "appshell-bell",
                a11y:label = "Notifications"
            ) {
                Lucide(icon = lucide::BELL)
                if move || count() > 0 {
                    Badge(variant = BadgeVariant::Destructive, class = "appshell-bell__count") {
                        {move || count().to_string()}
                    }
                } else {}
            }
            PopoverContent(
                placement = Placement::new(Side::Bottom, Align::End),
                class = "appshell-inbox"
            ) {
                row(class = "appshell-inbox__header") {
                    column {
                        text(class = "appshell-inbox__title") {"Notifications"}
                        text(class = "appshell-inbox__subtitle") {{move || match count() {
                            0 => "You’re all caught up.".to_owned(),
                            n => format!("{n} unread"),
                        }}}
                    }
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::Xs,
                        class = "appshell-inbox__read-all",
                        disabled = Signal::derive_local(move || count() == 0),
                        on:click = move |_| unread.set(BTreeSet::new())
                    ) {
                        Lucide(icon = lucide::CHECK_CHECK, size = IconSize::Sm)
                        text {"Mark all read"}
                    }
                }
                Separator()
                column(class = "appshell-inbox__list") {
                    {NOTIFICATIONS
                        .iter()
                        .map(|entry| view! { NotificationRow(entry = entry, unread = unread) }
                            .into_view())
                        .collect::<Vec<_>>()}
                }
                Separator()
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "appshell-inbox__all"
                ) {"View all notifications"}
            }
        }
    }
}

/// One notification; pressing it marks it read.
#[component]
fn NotificationRow(
    entry: &'static Notification,
    unread: RwSignal<BTreeSet<u32>, LocalStorage>,
) -> impl IntoView {
    let id = entry.id;
    let is_unread = move || unread.with(|set| set.contains(&id));

    view! {
        control(
            class = "appshell-note",
            tabindex = Focus::Sequential,
            attr:data-unread = move || is_unread().then(|| "true".to_owned()),
            on:click = move |_| {
                unread.update(|set| {
                    set.remove(&id);
                });
            }
        ) {
            Avatar(size = AvatarSize::Sm, label = entry.who) { AvatarFallback {{entry.initials}} }
            column(class = "appshell-note__body") {
                box(class = "appshell-note__text") {
                    text(class = "appshell-note__who") {{entry.who}}
                    text {{format!(" {} ", entry.what)}}
                    text(class = "appshell-note__target") {{entry.target}}
                }
                text(class = "appshell-note__when") {{entry.when}}
            }
            box(class = "appshell-note__dot")
        }
    }
}
