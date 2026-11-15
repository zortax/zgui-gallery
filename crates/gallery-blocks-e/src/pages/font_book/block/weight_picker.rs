use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;
use super::data::weight_name;

/// The weights from Regular to Bold, each set at its own weight in the family. Weights the
/// family does not have stay in the strip, disabled, so it never changes shape.
#[component]
pub fn WeightPicker(book: Book) -> impl IntoView {
    // One weight is always on: pressing the one that is on leaves it on.
    let value = Binding::controlled(
        Signal::derive_local(move || vec![book.weight.get().to_string()]),
        move |on: Vec<String>| {
            if let Some(weight) = on.first().and_then(|w| w.parse().ok()) {
                book.set_weight(weight);
            }
        },
    );
    let item = move |weight: u16| {
        let missing = Signal::derive_local(move || !book.spec().weights.contains(&weight));
        view! {
            ToggleGroupItem(
                value = weight.to_string(),
                disabled = missing,
                label = format!("{} {weight}", weight_name(weight)),
                class = "fb-weight__item",
                style:font-weight = weight.to_string()
            ) {
                {weight.to_string()}
            }
        }
        .into_view()
    };

    view! {
        ToggleGroup(
            value = value,
            variant = ToggleVariant::Outline,
            size = ToggleSize::Sm,
            label = "Weight",
            class = "fb-weight"
        ) {
            {item(400)}
            {item(500)}
            {item(600)}
            {item(700)}
        }
    }
}
