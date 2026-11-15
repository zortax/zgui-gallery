use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;

/// A small slider with an icon for what it sets and its value in a fixed slot, such as line
/// height (`1.20`) or letter spacing (`+0.02`). Double-clicking the value puts back the
/// default.
#[component]
pub fn TuneSlider(
    book: Book,
    icon: &'static str,
    label: &'static str,
    min: f64,
    max: f64,
    step: f64,
    read: fn(Book) -> f64,
    write: fn(Book, f64),
    show: fn(f64) -> String,
) -> impl IntoView {
    let start = read(book);
    let value = Binding::controlled(Signal::derive_local(move || read(book)), move |v: f64| {
        write(book, v)
    });

    view! {
        row(class = "fb-tune", a11y:role = {Role::Group}, a11y:label = label) {
            box(class = "fb-tune__icon", a11y:hidden = true) {
                Lucide(icon = icon, size = IconSize::Sm)
            }
            Slider(value = value, min = min, max = max, step = step, label = label, class = "fb-tune__slider")
            // A pointer shortcut only: the slider itself is what the keyboard reaches.
            box(class = "fb-tune__value", on:double_click = move |_| write(book, start)) {
                text {{move || show(read(book))}}
            }
        }
    }
}
