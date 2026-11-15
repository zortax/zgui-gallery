use zgui::prelude::*;
use zgui::{component, view};

use super::addr::Addr;
use super::book::{Book, Shown, Tone};
use super::hashes::HashesProps;

/// One cell. It shows its value and nothing else: the selection, the active cell and the
/// editor are drawn over the grid, so moving them never touches the cells.
#[component]
pub fn GridCell(book: Book, at: Addr) -> impl IntoView {
    // A memo per cell: when any cell changes the whole sheet is shown again, and the memo
    // stops the change here for every cell whose own text and style came out the same.
    let look = Memo::new(move |_| book.shown.with(|shown| shown.get(&at).cloned()));
    let pick = move |f: fn(&Shown) -> Option<String>| look.with(|look| look.as_ref().and_then(f));

    // A number cut short would read as a different number, so a number wider than its cell is
    // measured against the room it has and shows `####` instead. Only numbers are watched.
    let cell = NodeRef::new();
    let figures = NodeRef::new();
    let is_number = move || look.with(|look| look.as_ref().is_some_and(|l| l.number));
    let wanted = figures.observe_border_size_while(is_number);
    let room = cell.observe_content_size_while(is_number);
    let too_wide = move || {
        is_number()
            && wanted
                .get()
                .is_some_and(|size| size.width.0 > room.get().width.0 + 0.5)
    };

    view! {
        box(
            node_ref = cell,
            class = "sheet-cell",
            attr:data-align = move || pick(|l| Some(l.align.key().to_owned())),
            attr:data-fill = move || pick(|l| Some(l.style.fill.key().to_owned())),
            attr:data-bold = move || pick(|l| l.style.bold.then(|| "true".to_owned())),
            attr:data-italic = move || pick(|l| l.style.italic.then(|| "true".to_owned())),
            attr:data-spill = move || pick(|l| l.spill.then(|| "true".to_owned())),
            attr:data-tone = move || pick(|l| match l.tone {
                Tone::Plain => None,
                Tone::Negative => Some("negative".to_owned()),
                Tone::Error => Some("error".to_owned()),
            }),
            attr:data-too-wide = move || too_wide().then(|| "true".to_owned())
        ) {
            box(node_ref = figures, class = "sheet-cell__text") {
                text {{move || look.with(|look| look.as_ref().map(|l| l.text.clone()).unwrap_or_default())}}
            }
            if move || too_wide() {
                Hashes(room = room)
            } else {}
        }
    }
}
