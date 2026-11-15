use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const NOTIFICATIONS: &[(&str, &str)] = &[
    ("Olivia Martin commented on your post", "2 minutes ago"),
    ("Your export is ready to download", "12 minutes ago"),
    ("Jackson Lee invited you to Marketing", "1 hour ago"),
    ("Payment of $120.00 received", "3 hours ago"),
    ("Isabella Nguyen mentioned you", "Yesterday"),
    ("Weekly report: 12% more visitors", "Yesterday"),
    ("William Kim shared a file with you", "2 days ago"),
    ("Your trial ends in 3 days", "3 days ago"),
    ("Sofia Davis replied to your comment", "4 days ago"),
    ("New sign-in from Firefox on Linux", "5 days ago"),
];

#[component]
pub fn DrawerScrollable() -> impl IntoView {
    install_stylesheet("example-drawer-scrollable", include_str!("scrollable.css"));

    view! {
        Drawer {
            DrawerTrigger(variant = ButtonVariant::Outline, class = "drawer-scroll-trigger") {
                "Notifications"
            }
            // No grab handle; the drawer is capped at 80% of the window and the list scrolls.
            DrawerContent(handle = false) {
                column(class = "drawer-feed__frame") {
                    DrawerHeader {
                        DrawerTitle {"Notifications"}
                        DrawerDescription {"You have 10 unread messages."}
                    }
                    ScrollArea(class = "drawer-feed", label = "Notifications") {
                        Feed()
                    }
                    DrawerFooter {
                        DrawerClose(variant = ButtonVariant::Outline) {"Mark all as read"}
                    }
                }
            }
        }
    }
}

#[component]
fn Feed() -> impl IntoView {
    let items = NOTIFICATIONS
        .iter()
        .map(|(title, when)| {
            view! {
                column(class = "drawer-feed__item") {
                    text(class = "drawer-feed__title") {{*title}}
                    text(class = "drawer-feed__when") {{*when}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! { column(class = "drawer-feed__list") {{items}} }
}
