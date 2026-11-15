use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::console::Console;

/// What the list says when the filters leave nothing: floated over the empty list, so the
/// list keeps its size and its scrollbar.
#[component]
pub fn NoLines(console: Console) -> impl IntoView {
    let empty = move || console.visible.with(Vec::is_empty);
    let unfiltered = Signal::derive_local(move || !console.filtered());

    view! {
        column(class = "logcon-none", attr:data-on = move || empty().then(|| "true".to_owned())) {
            box(class = "logcon-none__icon") { Lucide(icon = lucide::TEXT_SEARCH) }
            text(class = "logcon-none__title") {"No lines match"}
            text(class = "logcon-none__text") {"Nothing at these levels came from this source in this time range."}
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                disabled = unfiltered,
                on:click = move |_| console.reset_filters()
            ) {
                "Reset filters"
            }
        }
    }
}
