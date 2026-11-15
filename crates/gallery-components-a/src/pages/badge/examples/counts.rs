use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("counts.css");

#[component]
pub fn BadgeCounts() -> impl IntoView {
    install_stylesheet("example-badge-counts", CSS);

    view! {
        column(class = "mailbox-nav") {
            Button(variant = ButtonVariant::Secondary, class = "mailbox-nav__item") {
                Lucide(icon = lucide::INBOX)
                "Inbox"
                spacer()
                Badge(class = "mailbox-nav__count") {"128"}
            }
            Button(variant = ButtonVariant::Ghost, class = "mailbox-nav__item") {
                Lucide(icon = lucide::FILE_TEXT)
                "Drafts"
                spacer()
                Badge(variant = BadgeVariant::Secondary, class = "mailbox-nav__count") {"9"}
            }
            Button(variant = ButtonVariant::Ghost, class = "mailbox-nav__item") {
                Lucide(icon = lucide::SEND)
                "Sent"
            }
            Button(variant = ButtonVariant::Ghost, class = "mailbox-nav__item") {
                Lucide(icon = lucide::TRIANGLE_ALERT)
                "Spam"
                spacer()
                Badge(variant = BadgeVariant::Destructive, class = "mailbox-nav__count") {"23"}
            }
            Button(variant = ButtonVariant::Ghost, class = "mailbox-nav__item") {
                Lucide(icon = lucide::ARCHIVE)
                "Archive"
                spacer()
                Badge(variant = BadgeVariant::Outline, class = "mailbox-nav__count") {"99+"}
            }
        }
    }
}
