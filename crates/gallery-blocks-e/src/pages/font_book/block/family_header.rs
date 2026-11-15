use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;
use super::install_slot::InstallSlotProps;

/// The selected family's name set in itself, a line about it, and what can be done with it.
#[component]
pub fn FamilyHeader(book: Book) -> impl IntoView {
    let name = move || book.spec().name;
    let favourite = Binding::controlled(
        Signal::derive_local(move || book.shelf_of(book.selected.get()).favourite),
        move |_: bool| book.toggle_favourite(book.selected.get_untracked()),
    );
    // One line in a fixed format, whatever the family: how many styles, its class, and
    // whether it is installed or previewed in a stand-in.
    let about = move || {
        let spec = book.spec();
        let installed = book.shelf_of(book.selected.get()).installed;
        let state = match (spec.bundled, installed) {
            (true, _) => "Installed with the app".to_owned(),
            (false, true) => "Installed, previewed in a system stand-in".to_owned(),
            (false, false) => "Not installed, previewed in a system stand-in".to_owned(),
        };
        format!("{} · {} · {state}", spec.styles_label(), spec.class.label())
    };

    view! {
        row(class = "fb-head") {
            column(class = "fb-head__titles") {
                text(class = "fb-head__name fb-face") {{move || name()}}
                text(class = "fb-head__about") {{move || about()}}
            }
            Toggle(
                pressed = favourite,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                label = "Favorite",
                class = "fb-head__favourite"
            ) {
                Lucide(icon = lucide::STAR)
            }
            InstallSlot(book = book)
        }
    }
}
