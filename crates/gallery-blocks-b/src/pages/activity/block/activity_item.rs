use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::vocab::SharedString;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::activity_extra::ActivityExtraProps;
use super::data::Activity;

/// One entry: who did what to which thing, when, and whether it has been read. Pressing it
/// marks it read; the button on the right flips it either way.
#[component]
pub fn ActivityItem(activity: Activity) -> impl IntoView {
    let unread = activity.unread;
    let flip_label = move || {
        SharedString::from(if unread.get() {
            "Mark as read"
        } else {
            "Mark as unread"
        })
    };
    let flip_icon = Signal::derive_local(move || {
        if unread.get() {
            lucide::CHECK
        } else {
            lucide::MAIL
        }
    });

    view! {
        row(
            class = "activity-item",
            attr:data-unread = move || unread.get().then(|| "true".to_owned()),
            attr:data-kind = activity.kind.key(),
            on:click = move |_| unread.set(false)
        ) {
            box(class = "activity-item__who") {
                Avatar(
                    size = AvatarSize::Lg,
                    class = "activity-avatar",
                    label = activity.actor.name,
                    attr:data-tone = Some(activity.actor.tone.to_string())
                ) {
                    AvatarFallback {{activity.actor.initials}}
                }
                box(class = "activity-item__kind") {
                    Lucide(icon = activity.kind.icon(), size = IconSize::Sm)
                }
            }
            column(class = "activity-item__body") {
                box(class = "activity-item__sentence") {
                    text(class = "activity-item__actor") {{activity.actor.name}}
                    text {{format!(" {} ", activity.action)}}
                    text(class = "activity-item__target") {{activity.target}}
                }
                ActivityExtra(activity = activity)
                text(class = "activity-item__time") {{activity.time}}
            }
            column(class = "activity-item__side") {
                box(class = "activity-item__dot")
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "activity-item__flip",
                    a11y:label = flip_label,
                    on:click:stop = move |_| unread.update(|u| *u = !*u)
                ) {
                    Lucide(icon = flip_icon)
                }
            }
        }
    }
}
