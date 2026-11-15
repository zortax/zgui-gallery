use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;

/// Lucide's star, filled. Lucide writes `fill="none"`, which a style sheet cannot override, so
/// the filled star is its own document whose paint is the element's `color`.
const SOLID_STAR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z"/></svg>"#;

/// Five stars for the current photo. Each holds the outline and the filled star in one cell
/// and shows one, so rating never changes a width. Pressing the star it already has clears the rating, and
/// the digits 0 to 5 set it from anywhere.
#[component]
pub fn StarRating(room: Darkroom) -> impl IntoView {
    let stars = move || room.marks_of(room.current.get()).stars;
    let buttons = (1..=5u8)
        .map(|n| {
            view! {
                control(
                    class = "pd-star",
                    tabindex = Focus::Sequential,
                    attr:data-on = move || (n <= stars()).then(|| "true".to_owned()),
                    a11y:role = {Role::RadioButton},
                    a11y:label = format!("{n} star{}", if n == 1 { "" } else { "s" }),
                    a11y:toggled_on = move || stars() == n,
                    on:click = move |_| room.set_stars(if stars() == n { 0 } else { n })
                ) {
                    stack(class = "pd-star__slot") {
                        Lucide(icon = lucide::STAR, size = IconSize::Sm, class = "pd-star__outline")
                        vector(class = "pd-star__solid", prop:svg = PropValue::from(SOLID_STAR))
                    }
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! {
        row(class = "pd-stars", a11y:role = {Role::RadioGroup}, a11y:label = "Rating") {
            {buttons}
        }
    }
}
