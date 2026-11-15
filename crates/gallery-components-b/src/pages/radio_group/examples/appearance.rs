use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui::radio_group::RadioContext;
use zgui_ui_primitives::Orientation;

const CSS: &str = include_str!("appearance.css");

#[component]
pub fn RadioGroupAppearance() -> impl IntoView {
    install_stylesheet("example-radio-group-appearance", CSS);

    view! {
        column(class = "appearance") {
            text(class = "appearance__title") {"Theme"}
            text(class = "appearance__lead") {"Select the theme for the dashboard."}
            RadioGroup(
                default_value = "light",
                orientation = Orientation::Horizontal,
                label = "Theme",
                class = "appearance__options"
            ) {
                ThemeTile(value = "light", name = "Light")
                ThemeTile(value = "dark", name = "Dark")
                ThemeTile(value = "system", name = "System")
            }
        }
    }
}

/// A miniature of the interface in one theme, with its radio underneath.
#[component]
fn ThemeTile(value: &'static str, name: &'static str) -> impl IntoView {
    let group = RadioContext::current();
    let chosen = move || group.is_some_and(|group| group.is_chosen(value));

    view! {
        column(
            class = "theme-tile",
            attr:data-chosen = move || chosen().then(|| "true".to_owned()),
            on:click = move |_| {
                if let Some(group) = group {
                    group.choose(value);
                }
            }
        ) {
            column(class = "theme-tile__art", attr:data-theme = value) {
                box(class = "theme-tile__bar theme-tile__bar--wide")
                box(class = "theme-tile__bar")
                box(class = "theme-tile__bar theme-tile__bar--short")
            }
            row(class = "theme-tile__label") {
                RadioGroupItem(value = value, label = name)
                text {{name}}
            }
        }
    }
}
