use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::apps::App;
use super::desktop::Desktop;
use super::window::Layout;

/// Minimize, maximize and close. The style sheet draws them as GNOME's round buttons on the
/// right or as macOS's coloured lights on the left, as Settings says.
///
/// Maximize and Restore are two icons in one cell, so the button never changes size. Presses
/// here stay here: they neither start a move of the window nor maximize it on a double-click.
#[component]
pub fn WindowButtons(desktop: Desktop, app: App) -> impl IntoView {
    let window = desktop.window(app);
    let maximized = move || window.layout.get() != Layout::Free;
    let flag = |on: bool| Some(on.to_string());

    view! {
        row(
            class = "de-win__buttons",
            on:pointer_down = move |ev| ev.stop_propagation(),
            on:double_click = move |ev| ev.stop_propagation()
        ) {
            control(
                class = "de-win__button de-win__button--minimize",
                tabindex = Focus::Sequential,
                a11y:role = {Role::Button},
                a11y:label = "Minimize",
                on:click = move |_| desktop.minimize(app)
            ) {
                Lucide(icon = lucide::MINUS, size = IconSize::Sm)
            }
            control(
                class = "de-win__button de-win__button--maximize",
                tabindex = Focus::Sequential,
                a11y:role = {Role::Button},
                a11y:label = move || if maximized() { "Restore" } else { "Maximize" },
                on:click = move |_| desktop.toggle_maximize(app)
            ) {
                stack(class = "de-win__swap") {
                    box(class = "de-win__swap-icon", attr:data-on = move || flag(!maximized())) {
                        Lucide(icon = lucide::SQUARE, size = IconSize::Sm)
                    }
                    box(class = "de-win__swap-icon", attr:data-on = move || flag(maximized())) {
                        Lucide(icon = lucide::COPY, size = IconSize::Sm)
                    }
                }
            }
            control(
                class = "de-win__button de-win__button--close",
                tabindex = Focus::Sequential,
                a11y:role = {Role::Button},
                a11y:label = "Close",
                on:click = move |_| desktop.close(app)
            ) {
                Lucide(icon = lucide::X, size = IconSize::Sm)
            }
        }
    }
}
