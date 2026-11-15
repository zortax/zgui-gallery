use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;

/// "Installed" and "Install" in one stacked slot, as wide as the wider of the two, so
/// installing a family swaps the label without moving the header.
#[component]
pub fn InstallSlot(book: Book) -> impl IntoView {
    let installed = move || book.shelf_of(book.selected.get()).installed;
    let shown = |on: bool| Some(on.to_string());

    view! {
        box(class = "fb-install fb-stack") {
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                disabled = true,
                class = "fb-install__done",
                attr:data-shown = move || shown(installed())
            ) {
                Lucide(icon = lucide::CIRCLE_CHECK)
                "Installed"
            }
            Button(
                size = ButtonSize::Sm,
                class = "fb-install__go",
                attr:data-shown = move || shown(!installed()),
                on:click = move |_| book.install(book.selected.get_untracked())
            ) {
                Lucide(icon = lucide::DOWNLOAD)
                "Install"
            }
        }
    }
}
