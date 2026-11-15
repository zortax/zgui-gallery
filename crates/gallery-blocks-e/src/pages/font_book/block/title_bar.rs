use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;

/// The application's name, where the library stands, and compare mode.
#[component]
pub fn TitleBar(book: Book) -> impl IntoView {
    let comparing = Binding::controlled(
        Signal::derive_local(move || book.comparing.get()),
        move |on: bool| book.set_comparing(on),
    );
    let place = move || book.collection.get().name();

    view! {
        row(class = "fb-title") {
            row(class = "fb-title__brand") {
                box(class = "fb-title__logo") { Lucide(icon = lucide::TYPE) }
                column(class = "fb-title__names") {
                    text(class = "fb-title__name") {"Font Book"}
                    text(class = "fb-title__place") {{move || place()}}
                }
            }
            spacer()
            Toggle(
                pressed = comparing,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                label = "Compare families",
                class = "fb-title__compare"
            ) {
                Lucide(icon = lucide::COLUMNS_3)
                "Compare"
            }
        }
    }
}
