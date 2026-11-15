use zgui::prelude::*;
use zgui::{component, view};

use super::data::{CREDITS, LICENSE};

/// Who made the app, by role.
#[component]
pub fn CreditsPanel() -> impl IntoView {
    view! {
        column(class = "sd-credits") {
            for index in move || (0..CREDITS.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                box(class = "sd-credits__group") {
                    text(class = "sd-credits__role") {{CREDITS[index].0}}
                    column(class = "sd-credits__names") {
                        for name in move || CREDITS[index].1.to_vec(), key = |n: &&str| *n {
                            text(class = "sd-credits__name") {{name}}
                        }
                    }
                }
            }
        }
    }
}

/// The license, which scrolls inside its panel. `overflow-y: scroll` keeps its gutter from the
/// start, so the text is set to one width in every theme.
#[component]
pub fn LicensePanel() -> impl IntoView {
    view! {
        column(class = "sd-license") {
            text(class = "sd-license__name") {"GNU General Public License, version 3 or later"}
            for index in move || (0..LICENSE.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                text(class = "sd-license__text") {{LICENSE[index]}}
            }
        }
    }
}
