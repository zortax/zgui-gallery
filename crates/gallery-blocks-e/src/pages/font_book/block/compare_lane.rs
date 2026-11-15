use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;
use super::data::FAMILIES;

/// The value of an empty lane in its picker.
const NONE: &str = "none";

/// One compare lane: a picker for its family and the sample set in it, on one line that ends
/// in an ellipsis. An empty lane keeps its height and says so.
///
/// The lane sets only `--fb-family` and `--fb-weight`; size, italic, spacing and features
/// come down from the main view, so every lane is set the same way.
#[component]
pub fn CompareLane(book: Book, lane: usize) -> impl IntoView {
    let family = move || book.lanes.with(|l| l[lane]);
    let choice = Binding::controlled(
        Signal::derive_local(move || family().map_or_else(|| NONE.to_owned(), |f| f.to_string())),
        move |value: String| book.set_lane(lane, value.parse().ok()),
    );
    let empty = Signal::derive_local(move || family().is_none());
    let stack = move || family().map(|f| FAMILIES[f].stack.to_owned());
    // The lane's family at the weight nearest the one asked for, in italic where it has one
    // at that weight.
    let face = move || family().map(|f| (f, FAMILIES[f].nearest_weight(book.weight.get())));
    let weight = move || face().map(|(_, w)| w.to_string());
    let italic = move || {
        face().map(|(f, w)| {
            let on = book.italic.get() && FAMILIES[f].has_italic(w);
            if on { "italic" } else { "normal" }.to_owned()
        })
    };
    let line = move || {
        let sample = book.sample.get();
        if sample.trim().is_empty() {
            "The sample appears here".to_owned()
        } else {
            sample
        }
    };

    view! {
        column(
            class = "fb-lane",
            attr:data-empty = move || empty.get().then(|| "true".to_owned()),
            var:--fb-family = stack,
            var:--fb-weight = weight,
            var:--fb-slant = italic
        ) {
            row(class = "fb-lane__head") {
                text(class = "fb-lane__number") {{format!("{}", lane + 1)}}
                Select(value = choice) {
                    SelectTrigger(size = SelectTriggerSize::Sm, label = format!("Family in lane {}", lane + 1), class = "fb-lane__pick") {
                        SelectValue(placeholder = "Choose a family")
                    }
                    SelectContent {
                        SelectItem(value = NONE, text = "None") {"None"}
                        for index in move || (0..FAMILIES.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                            SelectItem(value = index.to_string(), text = FAMILIES[index].name) {{FAMILIES[index].name}}
                        }
                    }
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    disabled = empty,
                    class = "fb-lane__clear",
                    a11y:label = format!("Empty lane {}", lane + 1),
                    on:click = move |_| book.set_lane(lane, None)
                ) {
                    Lucide(icon = lucide::X)
                }
            }
            box(class = "fb-lane__stage fb-stack") {
                box(class = "fb-lane__sample fb-face fb-sized", attr:data-shown = move || Some((!empty.get()).to_string())) {{move || line()}}
                box(class = "fb-lane__empty", attr:data-shown = move || Some(empty.get().to_string())) {"Pick a family to compare"}
            }
        }
    }
}
