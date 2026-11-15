use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;
use super::data::FAMILIES;
use super::family_name::FamilyNameProps;

/// Every row's height, in CSS pixels, as `block.css` sets it. Rows are placed at multiples of
/// it, which is what lets them slide.
pub const ROW_HEIGHT: f32 = 54.0;

/// One family: its name set in itself on a line of its own, and under it how many styles it
/// has and its class. A favourite's star has its place whether it shows or not.
///
/// The row is not a tab stop of its own: the list is, and the arrow keys move the selection.
#[component]
pub fn FamilyRow(book: Book, index: usize, node: NodeRef) -> impl IntoView {
    let spec = &FAMILIES[index];
    let slot = move || book.rows.with(|rows| rows.iter().position(|i| *i == index));
    // A row that leaves keeps its last place, so it fades out where it was.
    let last = StoredValue::new(0usize);
    let place = move || {
        if let Some(at) = slot() {
            last.set_value(at);
        }
        last.get_value()
    };
    let transform = move || Some(format!("translateY({}px)", place() as f32 * ROW_HEIGHT));
    let hidden = move || slot().is_none();
    let selected = move || book.selected.get() == index;
    let flag = |on: bool| on.then(|| "true".to_owned());
    let installed = move || book.shelf_of(index).installed;
    let favourite = move || book.shelf_of(index).favourite;
    let detail = move || {
        if installed() {
            spec.styles_label()
        } else {
            "Not installed".to_owned()
        }
    };

    view! {
        box(
            class = "fb-row-slot",
            style:transform = transform,
            attr:data-hidden = move || flag(hidden()),
            a11y:hidden = move || hidden()
        ) {
            control(
                class = "fb-row",
                node_ref = node,
                tabindex = Focus::Programmatic,
                attr:data-selected = move || flag(selected()),
                attr:data-installed = move || Some(installed().to_string()),
                a11y:role = {Role::ListBoxOption},
                a11y:label = spec.name,
                a11y:selected = move || selected(),
                on:click = move |_| book.select(index)
            ) {
                FamilyName(book = book, index = index)
                row(class = "fb-row__meta") {
                    text(class = "fb-row__detail") {{move || detail()}}
                    box(class = "fb-row__star", attr:data-on = move || flag(favourite())) {
                        Lucide(icon = lucide::STAR, size = IconSize::Sm)
                    }
                    Badge(variant = BadgeVariant::Outline, class = "fb-row__class") {{spec.class.label()}}
                }
            }
        }
    }
}
