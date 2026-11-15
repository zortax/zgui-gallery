use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::vocab::SortDirection;
use zgui::{component, view};

use super::keymap::Keymap;
use super::model::SortKey;

/// The column headings. They stick to the top of the scrolled table, so they share the rows'
/// column tracks and the scrollbar's gutter.
#[component]
pub fn TableHead(keymap: Keymap) -> impl IntoView {
    view! {
        row(class = "keymap-head", a11y:role = {Role::Row}) {
            HeadCell(keymap = keymap, key = SortKey::Command, label = "Command")
            HeadCell(keymap = keymap, key = SortKey::Keybinding, label = "Keybinding")
            HeadCell(keymap = keymap, key = SortKey::When, label = "When")
            HeadCell(keymap = keymap, key = SortKey::Source, label = "Source")
        }
    }
}

/// One heading. A press sorts by its column, and a second press reverses the order; the arrow
/// that says which way sits in a slot that is always there.
#[component]
fn HeadCell(keymap: Keymap, key: SortKey, label: &'static str) -> impl IntoView {
    let sorted = move || {
        let (by, ascending) = keymap.sort.get();
        (by == key).then_some(ascending)
    };
    let flag = |on: bool| on.then(|| "true".to_owned());
    // A column header announces which way it is sorted, and nothing when it is not.
    let header =
        Attrs::new().a11y_from(A11yBinding::new(Role::ColumnHeader).step(
            move |a11y| match sorted() {
                Some(true) => a11y.sort_direction(SortDirection::Ascending),
                Some(false) => a11y.sort_direction(SortDirection::Descending),
                None => a11y,
            },
        ));

    view! {
        control(
            class = "keymap-head__cell",
            {..header},
            a11y:label = label,
            attr:data-sorted = move || flag(sorted().is_some()),
            on:click = move |_| keymap.sort.update(|(by, ascending)| {
                if *by == key {
                    *ascending = !*ascending;
                } else {
                    (*by, *ascending) = (key, true);
                }
            })
        ) {
            text {{label}}
            stack(class = "keymap-head__arrow") {
                box(attr:data-shown = move || flag(sorted() != Some(false))) {
                    Lucide(icon = lucide::ARROW_UP, size = IconSize::Sm)
                }
                box(attr:data-shown = move || flag(sorted() == Some(false))) {
                    Lucide(icon = lucide::ARROW_DOWN, size = IconSize::Sm)
                }
            }
        }
    }
}
