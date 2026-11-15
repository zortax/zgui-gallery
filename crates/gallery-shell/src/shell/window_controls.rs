//! Minimise, maximise and close.

use zgui::prelude::*;
use zgui::{component, view};

use gallery_kit::icons::{LucideProps, lucide};

/// The window buttons at the end of the title bar. Each one stops the press before the bar
/// behind it starts a window move.
#[component]
pub(crate) fn WindowControls() -> impl IntoView {
    let window = use_window();
    let restore = {
        let window = window.clone();
        Signal::derive_local(move || {
            if window.maximized().get() {
                lucide::COPY
            } else {
                lucide::SQUARE
            }
        })
    };

    view! {
        row(class = "wincontrols") {
            control(
                class = "wincontrol",
                tabindex = Focus::Programmatic,
                a11y:label = "Minimise",
                on:pointer_down = window.no_drag_handler(),
                on:click = {
                    let window = window.clone();
                    move |_| window.minimize()
                }
            ) {
                Lucide(icon = lucide::MINUS, size = zgui_ui_icons::IconSize::Sm)
            }
            control(
                class = "wincontrol",
                tabindex = Focus::Programmatic,
                a11y:label = "Maximise",
                on:pointer_down = window.no_drag_handler(),
                on:click = {
                    let window = window.clone();
                    move |_| window.toggle_maximized()
                }
            ) {
                Lucide(icon = restore, size = zgui_ui_icons::IconSize::Sm)
            }
            control(
                class = "wincontrol wincontrol--close",
                tabindex = Focus::Programmatic,
                a11y:label = "Close",
                on:pointer_down = window.no_drag_handler(),
                on:click = {
                    let window = window.clone();
                    move |_| window.close()
                }
            ) {
                Lucide(icon = lucide::X, size = zgui_ui_icons::IconSize::Sm)
            }
        }
    }
}
