use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::App;
use super::inbox::Item;
use super::notification_list::DismissButtons;
use super::shell::Shell;

/// An app's heading over its notifications, with a button that dismisses all of them. It is
/// placed like a row, and fades out with the last of its notifications.
#[component]
pub fn NotificationHeading(shell: Shell, app: App, buttons: DismissButtons) -> impl IntoView {
    let inbox = shell.inbox;
    let slot = move || inbox.layout().headings[app as usize];
    let last = StoredValue::new(0.0_f32);
    let transform = move || {
        if let Some(y) = slot() {
            last.set_value(y);
        }
        Some(format!("translateY({}px)", last.get_value()))
    };
    let gone = move || slot().is_none();
    let count = move || inbox.count_of(app);

    view! {
        row(
            class = "qs-note-head",
            style:transform = transform,
            attr:data-gone = move || Some(gone().to_string())
        ) {
            box(class = "qs-note-head__badge", style:background-color = Some(app.tint().to_owned())) {
                Lucide(icon = app.icon(), size = IconSize::Sm)
            }
            text(class = "qs-note-head__app") {{app.name()}}
            text(class = "qs-note-head__count") {{move || count().to_string()}}
            control(
                class = "qs-note-head__dismiss",
                node_ref = buttons.of(Item::Heading(app)),
                tabindex = Focus::Sequential,
                a11y:role = {Role::Button},
                a11y:label = format!("Dismiss all from {}", app.name()),
                on:click = move |_| buttons.dismiss(inbox, Item::Heading(app))
            ) {
                Lucide(icon = lucide::X, size = IconSize::Sm)
            }
        }
    }
}
