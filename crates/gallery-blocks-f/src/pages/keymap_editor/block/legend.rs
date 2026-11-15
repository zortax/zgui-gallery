use zgui::prelude::*;
use zgui::{component, view};

use super::model::Category;

/// What the keys' colours mean.
#[component]
pub fn Legend() -> impl IntoView {
    view! {
        row(class = "keymap-legend", a11y:role = {Role::List}, a11y:label = "Colour key") {
            {{Category::ALL
                .iter()
                .map(|category| view! {
                    row(class = "keymap-legend__item", attr:data-cat = {Some(category.slug().to_owned())}) {
                        box(class = "keymap-legend__swatch")
                        text {{category.name()}}
                    }
                }.into_view())
                .collect::<Vec<_>>()}}
            row(class = "keymap-legend__item", attr:data-prefix = "true") {
                box(class = "keymap-legend__swatch")
                text {"Starts a chord"}
            }
        }
    }
}
