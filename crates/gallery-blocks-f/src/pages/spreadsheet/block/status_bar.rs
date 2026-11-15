use zgui::prelude::*;
use zgui::{component, view};

use super::book::{Book, Editing};
use super::format::grouped;

/// The mode, a line that explains an error in the active cell, and the sum, average and count
/// of the selection. Every value has a fixed slot, so a longer number never moves its
/// neighbours.
#[component]
pub fn StatusBar(book: Book) -> impl IntoView {
    let mode = move || match book.editing.get() {
        None => "ready",
        Some(_) if book.pointing.with(Option::is_some) => "point",
        Some(Editing::Enter) => "enter",
        Some(Editing::Edit | Editing::Bar) => "edit",
    };
    let shows = move |which: &'static str| (mode() == which).then(|| "true".to_owned());
    let error = move || book.active_error();
    let stats = move || book.stats();
    let number = |n: Option<f64>| n.map_or_else(|| "—".to_owned(), |n| grouped(n, 2));

    view! {
        row(class = "sheet-status") {
            // The modes share one slot, as wide as the widest of them.
            box(class = "sheet-status__mode") {
                text(attr:data-shown = move || shows("ready")) {"Ready"}
                text(attr:data-shown = move || shows("enter")) {"Enter"}
                text(attr:data-shown = move || shows("edit")) {"Edit"}
                text(attr:data-shown = move || shows("point")) {"Point"}
            }
            text(
                class = "sheet-status__message",
                attr:data-shown = move || error().map(|_| "true".to_owned())
            ) {
                {move || error().map(|e| e.explain()).unwrap_or("")}
            }
            Stat(label = "Sum", value = Signal::derive_local(move || {
                let (sum, _, count) = stats();
                number((count > 0).then_some(sum))
            }))
            Stat(label = "Average", value = Signal::derive_local(move || number(stats().1)))
            Stat(label = "Count", value = Signal::derive_local(move || stats().2.to_string()))
        }
    }
}

#[component]
fn Stat(label: &'static str, value: Signal<String, LocalStorage>) -> impl IntoView {
    view! {
        row(class = "sheet-stat") {
            text(class = "sheet-stat__label") {{label}}
            text(class = "sheet-stat__value") {{move || value.get()}}
        }
    }
}
