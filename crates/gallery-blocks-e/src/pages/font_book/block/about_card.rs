use zgui::prelude::*;
use zgui::{component, view};

use super::book::Book;
use super::data::LICENSE;

/// Designer, license, version and format, one line each.
#[component]
pub fn AboutCard(book: Book) -> impl IntoView {
    let line = move |term: &'static str, value: fn(Book) -> String| {
        view! {
            row(class = "fb-about__line") {
                text(class = "fb-about__term") {{term}}
                text(class = "fb-about__value") {{move || value(book)}}
            }
        }
        .into_view()
    };

    view! {
        column(class = "fb-info__card fb-about") {
            text(class = "fb-info__title") {"About"}
            {line("Designer", |b| b.spec().designer.to_owned())}
            {line("License", |_| LICENSE.to_owned())}
            {line("Version", |b| b.spec().version.to_owned())}
            {line("Format", format)}
        }
    }
}

/// How the family comes, and whether it is installed.
fn format(book: Book) -> String {
    let spec = book.spec();
    if book.shelf_of(book.selected.get()).installed {
        spec.format.to_owned()
    } else {
        format!("{}, not installed", spec.format)
    }
}
