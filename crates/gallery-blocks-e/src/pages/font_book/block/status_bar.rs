use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::book::Book;
use super::data::FAMILIES;
use super::unicode::{code, glyph, name};

/// The line along the bottom: how many families and styles are installed, the picked glyph,
/// and a note when one is copied. Each sits in a slot of its own width, so none of them
/// moves another.
#[component]
pub fn StatusBar(book: Book) -> impl IntoView {
    let installed = move || {
        book.shelf.with(|s| {
            (0..FAMILIES.len())
                .filter(|i| s[*i].installed)
                .collect::<Vec<_>>()
        })
    };
    let families = move || format!("{:>2} families", installed().len());
    let styles = move || {
        let n: usize = installed().iter().map(|i| FAMILIES[*i].styles()).sum();
        format!("{n:>3} styles")
    };
    let picked = move || book.glyph.get().map_or_else(|| "U+----".to_owned(), code);
    let picked_name = move || book.glyph.get().map_or("No glyph picked", name);

    view! {
        row(class = "fb-status", a11y:role = {Role::Status}) {
            text(class = "fb-status__slot fb-status__families") {{move || families()}}
            text(class = "fb-status__slot fb-status__styles") {{move || styles()}}
            row(class = "fb-status__slot fb-status__glyph") {
                text(class = "fb-status__code") {{move || picked()}}
                text(class = "fb-status__name") {{move || picked_name()}}
            }
            spacer()
            // Mounted afresh on every copy, so its keyframes start over each time. It names the
            // glyph picked when it mounted, which is the one copied.
            box(class = "fb-status__copied-slot") {
                for n in move || vec![book.copies.get()], key = |n: &u32| *n {
                    row(class = "fb-status__copied", attr:data-fresh = (n > 0).then(|| "true".to_owned())) {
                        Lucide(icon = lucide::COPY, size = IconSize::Sm)
                        text {{format!("Copied “{}”", book.glyph.get_untracked().map(glyph).unwrap_or_default())}}
                    }
                }
            }
        }
    }
}
