use zgui::prelude::*;
use zgui::{component, view};

/// One setting: its name and a line about it on the left, its control on the right.
#[component]
pub fn SettingRow(title: &'static str, detail: &'static str, children: Children) -> impl IntoView {
    view! {
        row(class = "de-setting") {
            column(class = "de-setting__text") {
                text(class = "de-setting__title") {{title}}
                text(class = "de-setting__detail") {{detail}}
            }
            {children.into_view_once()}
        }
    }
}
