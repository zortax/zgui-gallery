use zgui::prelude::*;
use zgui::{component, view};

use super::data::Thumb;

/// A file's picture: a box of fixed size before anything is in it, with one drawing per kind
/// of file stacked inside and the right one showing.
#[component]
pub fn Thumbnail(thumb: Signal<Thumb, LocalStorage>) -> impl IntoView {
    let shown = move |kind: Thumb| move || Some((thumb.get() == kind).to_string());

    view! {
        stack(class = "launcher-thumb", a11y:hidden = true) {
            box(class = "launcher-thumb__art launcher-thumb__art--page", attr:data-shown = shown(Thumb::Document)) {
                box(class = "launcher-thumb__sheet") {
                    box(class = "launcher-thumb__heading")
                    box(class = "launcher-thumb__line")
                    box(class = "launcher-thumb__line")
                    box(class = "launcher-thumb__line launcher-thumb__line--short")
                    box(class = "launcher-thumb__chart")
                    box(class = "launcher-thumb__line")
                    box(class = "launcher-thumb__line launcher-thumb__line--short")
                }
            }
            box(class = "launcher-thumb__art launcher-thumb__art--sheet", attr:data-shown = shown(Thumb::Sheet)) {
                box(class = "launcher-thumb__grid")
            }
            box(class = "launcher-thumb__art launcher-thumb__art--photo", attr:data-shown = shown(Thumb::Photo)) {
                box(class = "launcher-thumb__sun")
                box(class = "launcher-thumb__ridge")
                box(class = "launcher-thumb__water")
            }
            box(class = "launcher-thumb__art launcher-thumb__art--mockup", attr:data-shown = shown(Thumb::Mockup)) {
                box(class = "launcher-thumb__window") {
                    box(class = "launcher-thumb__field")
                    box(class = "launcher-thumb__line")
                    box(class = "launcher-thumb__line launcher-thumb__line--short")
                    box(class = "launcher-thumb__line")
                }
            }
            box(class = "launcher-thumb__art launcher-thumb__art--text", attr:data-shown = shown(Thumb::Text)) {
                box(class = "launcher-thumb__sheet") {
                    box(class = "launcher-thumb__heading")
                    box(class = "launcher-thumb__line")
                    box(class = "launcher-thumb__line launcher-thumb__line--short")
                    box(class = "launcher-thumb__line")
                    box(class = "launcher-thumb__line")
                    box(class = "launcher-thumb__line launcher-thumb__line--short")
                }
            }
            box(class = "launcher-thumb__art launcher-thumb__art--code", attr:data-shown = shown(Thumb::Code)) {
                box(class = "launcher-thumb__code")
            }
        }
    }
}
