use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::NOTES;
use super::inbox::Item;
use super::notification_list::DismissButtons;
use super::shell::Shell;

/// One notification: who or what sent it, when, a line of it, and a button that dismisses it.
///
/// It is placed with `translateY` at the slot the inbox works out. When it is dismissed it keeps
/// its last place and fades there, while the rows under it slide up into its slot.
#[component]
pub fn NotificationRow(shell: Shell, index: usize, buttons: DismissButtons) -> impl IntoView {
    let inbox = shell.inbox;
    let note = NOTES[index];
    let slot = move || inbox.layout().rows[index];
    let last = StoredValue::new(0.0_f32);
    let transform = move || {
        if let Some(y) = slot() {
            last.set_value(y);
        }
        Some(format!("translateY({}px)", last.get_value()))
    };
    let gone = move || slot().is_none();

    view! {
        row(
            class = "qs-note",
            style:transform = transform,
            attr:data-gone = move || Some(gone().to_string()),
            a11y:role = {Role::Group},
            a11y:label = format!("{}: {}", note.app.name(), note.title)
        ) {
            column(class = "qs-note__text") {
                row(class = "qs-note__top") {
                    text(class = "qs-note__title") {{note.title}}
                    text(class = "qs-note__time") {{note.time}}
                }
                text(class = "qs-note__body") {{note.body}}
            }
            control(
                class = "qs-note__dismiss",
                node_ref = buttons.of(Item::Note(index)),
                tabindex = Focus::Sequential,
                a11y:role = {Role::Button},
                a11y:label = "Dismiss",
                on:click = move |_| buttons.dismiss(inbox, Item::Note(index))
            ) {
                Lucide(icon = lucide::X, size = IconSize::Sm)
            }
        }
    }
}
