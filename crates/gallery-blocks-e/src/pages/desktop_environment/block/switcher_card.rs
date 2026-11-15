use zgui::prelude::*;
use zgui::{component, view};

use super::apps::App;
use super::desktop::Desktop;
use super::mini_window::MiniWindowProps;

/// One window in the switcher: its chrome drawn small and its application's name.
#[component]
pub fn SwitcherCard(desktop: Desktop, index: usize, app: App) -> impl IntoView {
    let switcher = desktop.switcher;
    let chosen = move || switcher.index.get() == index;

    view! {
        column(
            class = "de-switcher__card",
            attr:data-chosen = move || Some(chosen().to_string()),
            a11y:role = {Role::ListBoxOption},
            a11y:label = app.title(),
            a11y:selected = chosen,
            on:click = move |ev| {
                ev.stop_propagation();
                switcher.index.set(index);
                desktop.switch_finish();
            }
        ) {
            box(class = "de-switcher__thumb") { MiniWindow(app = app) }
            box(class = "de-switcher__name") { text {{app.name()}} }
        }
    }
}
