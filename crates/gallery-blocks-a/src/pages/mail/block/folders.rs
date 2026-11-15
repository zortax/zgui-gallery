use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{CATEGORIES, FOLDERS, Folder};
use super::mail::Mailbox;

/// The left pane: the account, the folders and the categories, each with its unread count.
#[component]
pub fn Folders() -> impl IntoView {
    view! {
        column(class = "mail-folders") {
            row(class = "mail-account") {
                Avatar(size = AvatarSize::Sm, label = "Alicia Koch") { AvatarFallback {"AK"} }
                column(class = "mail-account__text") {
                    text(class = "mail-account__name") {"Alicia Koch"}
                    text(class = "mail-account__email") {"alicia@example.com"}
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "New message"
                ) {
                    Lucide(icon = lucide::SQUARE_PEN, size = IconSize::Sm)
                }
            }
            Separator()
            column(class = "mail-folders__group", a11y:role = Role::List) {
                {FOLDERS
                    .iter()
                    .map(|folder| view! { FolderLink(folder = folder) }.into_view())
                    .collect::<Vec<_>>()}
            }
            Separator()
            text(class = "mail-folders__heading") {"Categories"}
            column(class = "mail-folders__group", a11y:role = Role::List) {
                {CATEGORIES
                    .iter()
                    .map(|folder| view! { FolderLink(folder = folder) }.into_view())
                    .collect::<Vec<_>>()}
            }
        }
    }
}

#[component]
fn FolderLink(folder: &'static Folder) -> impl IntoView {
    let mailbox = Mailbox::current();
    let active = move || mailbox.folder.get() == folder.id;
    let count = move || match mailbox.unread_in(folder.id) {
        0 => String::new(),
        count => count.to_string(),
    };

    view! {
        control(
            class = "mail-folder",
            tabindex = Focus::Sequential,
            a11y:role = Role::Link,
            attr:data-active = move || active().then(|| "true".to_owned()),
            on:click = move |_| {
                mailbox.folder.set(folder.id.to_owned());
                match mailbox.messages_in(folder.id).first() {
                    Some(message) => mailbox.open(message.id),
                    None => mailbox.selected.set(None),
                }
            }
        ) {
            Lucide(icon = folder.icon, size = IconSize::Sm)
            text(class = "mail-folder__label") {{folder.label}}
            text(class = "mail-folder__count") {{count}}
        }
    }
}
