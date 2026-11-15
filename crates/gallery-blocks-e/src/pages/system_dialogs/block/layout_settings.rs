use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{MARGINS, PAPERS};
use super::dialogs::Dialogs;

/// How the pages land on paper: size, orientation, sides, colour, pages per sheet, margins
/// and scale. Every change redraws the preview beside them.
///
/// Colour stays in its group on a black-and-white printer, disabled, with Grayscale chosen.
#[component]
pub fn LayoutSettings(dialogs: Dialogs) -> impl IntoView {
    let print = dialogs.print;
    let one = |value: &'static str| vec![value.to_owned()];
    let orientation = Binding::controlled(
        Signal::derive_local(move || {
            one(if print.landscape.get() {
                "landscape"
            } else {
                "portrait"
            })
        }),
        move |picked: Vec<String>| {
            if let Some(value) = picked.first() {
                print.landscape.set(value == "landscape");
            }
        },
    );
    let colour = Binding::controlled(
        Signal::derive_local(move || {
            one(if print.in_grayscale() {
                "gray"
            } else {
                "colour"
            })
        }),
        move |picked: Vec<String>| {
            if let Some(value) = picked.first() {
                print.grayscale.set(value == "gray");
            }
        },
    );
    let per_sheet = Binding::controlled(
        Signal::derive_local(move || print.per_sheet.get()),
        move |value: String| print.set_per_sheet(value),
    );
    let mono = Signal::derive_local(move || !print.colour_possible());

    view! {
        box(class = "sd-form") {
            label(class = "sd-form__label") {"Paper"}
            Select(value = print.paper) {
                SelectTrigger(size = SelectTriggerSize::Sm, label = "Paper size", class = "sd-form__select") { SelectValue() }
                SelectContent {
                    for index in move || (0..PAPERS.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                        SelectItem(value = index.to_string()) {{PAPERS[index].name}}
                    }
                }
            }
            label(class = "sd-form__label") {"Orientation"}
            ToggleGroup(value = orientation, variant = ToggleVariant::Outline, size = ToggleSize::Sm, label = "Orientation", class = "sd-form__toggles") {
                ToggleGroupItem(value = "portrait", class = "sd-form__toggle") { Lucide(icon = lucide::RECTANGLE_VERTICAL) "Portrait" }
                ToggleGroupItem(value = "landscape", class = "sd-form__toggle") { Lucide(icon = lucide::RECTANGLE_HORIZONTAL) "Landscape" }
            }
            label(class = "sd-form__label") {"Two-sided"}
            Select(value = print.sides) {
                SelectTrigger(size = SelectTriggerSize::Sm, label = "Two-sided", class = "sd-form__select") { SelectValue() }
                SelectContent {
                    SelectItem(value = "off") {"One-sided"}
                    SelectItem(value = "long") {"Flip on long edge"}
                    SelectItem(value = "short") {"Flip on short edge"}
                }
            }
            label(class = "sd-form__label") {"Colour"}
            ToggleGroup(value = colour, variant = ToggleVariant::Outline, size = ToggleSize::Sm, label = "Colour", class = "sd-form__toggles") {
                ToggleGroupItem(value = "colour", disabled = mono, class = "sd-form__toggle") { Lucide(icon = lucide::PALETTE) "Colour" }
                ToggleGroupItem(value = "gray", class = "sd-form__toggle") { Lucide(icon = lucide::CONTRAST) "Grayscale" }
            }
            label(class = "sd-form__label") {"Per sheet"}
            Select(value = per_sheet) {
                SelectTrigger(size = SelectTriggerSize::Sm, label = "Pages per sheet", class = "sd-form__select") { SelectValue() }
                SelectContent {
                    SelectItem(value = "1") {"1 page per sheet"}
                    SelectItem(value = "2") {"2 pages per sheet"}
                    SelectItem(value = "4") {"4 pages per sheet"}
                    SelectItem(value = "6") {"6 pages per sheet"}
                }
            }
            label(class = "sd-form__label") {"Margins"}
            Select(value = print.margins) {
                SelectTrigger(size = SelectTriggerSize::Sm, label = "Margins", class = "sd-form__select") { SelectValue() }
                SelectContent {
                    for index in move || (0..MARGINS.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                        SelectItem(value = index.to_string()) {{MARGINS[index].0}}
                    }
                }
            }
            label(class = "sd-form__label") {"Scale"}
            row(class = "sd-form__inline") {
                Slider(value = print.scale, min = 25.0, max = 200.0, step = 5.0, label = "Scale", class = "sd-print__scale")
                text(class = "sd-print__scale-value") {{move || format!("{:.0}%", print.scale.get())}}
            }
        }
    }
}
