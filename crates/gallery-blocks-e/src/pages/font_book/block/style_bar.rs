use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;
use super::data::SIZE_RANGE;
use super::size_field::SizeFieldProps;
use super::tune_slider::TuneSliderProps;
use super::weight_picker::WeightPickerProps;

/// The sample text and how it is set: size, weight, italic, line height and letter spacing.
/// They apply to every tab and to compare mode.
#[component]
pub fn StyleBar(book: Book) -> impl IntoView {
    let size = Binding::controlled(
        Signal::derive_local(move || book.size.get()),
        move |v: f64| book.set_size(v),
    );
    let italic = Binding::controlled(
        Signal::derive_local(move || book.italic_shown()),
        move |on: bool| book.set_italic(on),
    );
    let no_italic = Signal::derive_local(move || !book.italic_available());

    view! {
        column(class = "fb-style") {
            row(class = "fb-style__row") {
                // The field is set in the family itself, at a size that fits the bar.
                Input(
                    value = book.sample,
                    placeholder = "Type a sample",
                    label = "Sample text",
                    class = "fb-style__sample fb-face"
                )
                SizeField(book = book)
                Slider(
                    value = size,
                    min = SIZE_RANGE.0,
                    max = SIZE_RANGE.1,
                    step = 1.0,
                    label = "Size",
                    class = "fb-style__size"
                )
            }
            row(class = "fb-style__row") {
                WeightPicker(book = book)
                Toggle(
                    pressed = italic,
                    disabled = no_italic,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Italic",
                    class = "fb-style__italic"
                ) {
                    Lucide(icon = lucide::ITALIC)
                }
                spacer()
                TuneSlider(
                    icon = lucide::MOVE_VERTICAL,
                    label = "Line height",
                    min = 0.8,
                    max = 2.0,
                    step = 0.05,
                    read = |b: Book| b.leading.get(),
                    write = |b: Book, v: f64| b.set_leading(v),
                    show = |v: f64| format!("{v:.2}"),
                    book = book
                )
                TuneSlider(
                    icon = lucide::MOVE_HORIZONTAL,
                    label = "Letter spacing",
                    min = -0.1,
                    max = 0.3,
                    step = 0.01,
                    read = |b: Book| b.tracking.get(),
                    write = |b: Book, v: f64| b.set_tracking(v),
                    show = |v: f64| format!("{v:+.2}"),
                    book = book
                )
            }
        }
    }
}
