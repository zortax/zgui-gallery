use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::book::Book;
use super::model::Fill;

/// The fill colour: a paint bucket over a bar of the active cell's fill, opening a palette.
#[component]
pub fn FillColour(book: Book) -> impl IntoView {
    let open = RwSignal::new_local(false);
    view! {
        Popover(open = open) {
            PopoverTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                class = "sheet-fill-button",
                a11y:label = "Fill colour"
            ) {
                column(class = "sheet-fill-button__face") {
                    Lucide(icon = lucide::PAINT_BUCKET, size = IconSize::Sm)
                    box(
                        class = "sheet-fill-button__bar",
                        attr:data-fill = move || Some(book.active_style().fill.key().to_owned())
                    )
                }
            }
            PopoverContent(placement = Placement::new(Side::Bottom, Align::Start), class = "sheet-palette") {
                text(class = "sheet-palette__title") {"Fill colour"}
                Swatches(book = book, open = open)
            }
        }
    }
}

/// One swatch per fill. The popover's content is rebuilt each time it opens, so the swatches
/// are built here from `Copy` values rather than captured.
#[component]
fn Swatches(book: Book, open: RwSignal<bool, LocalStorage>) -> impl IntoView {
    let swatches = Fill::ALL
        .into_iter()
        .map(|fill| {
            view! {
                control(
                    class = "sheet-swatch",
                    tabindex = Focus::Sequential,
                    a11y:role = {Role::Button},
                    a11y:label = fill.label(),
                    attr:data-fill = {Some(fill.key().to_owned())},
                    attr:data-current = move || (book.active_style().fill == fill).then(|| "true".to_owned()),
                    on:click = move |_| {
                        book.set_fill(fill);
                        open.set(false);
                    }
                ) {
                    box(class = "sheet-swatch__chip", attr:data-fill = {Some(fill.key().to_owned())})
                    text(class = "sheet-swatch__name") {{fill.label()}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! { box(class = "sheet-palette__grid") {{swatches}} }
}
