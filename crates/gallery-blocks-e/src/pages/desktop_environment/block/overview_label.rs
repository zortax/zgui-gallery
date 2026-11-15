use zgui::prelude::*;
use zgui::{component, view};

use super::apps::App;
use super::desktop::Desktop;

/// A window's name under its place in the grid, as wide as the window is drawn there.
#[component]
pub fn OverviewLabel(desktop: Desktop, app: App) -> impl IntoView {
    let window = desktop.window(app);
    let slot = move || {
        let desk = desktop.size();
        let r = window.rect(desk);
        desktop
            .overview_slots()
            .into_iter()
            .find(|(a, _)| *a == app)
            .map(|(_, s)| (s.x, s.y + r.h * s.scale + 10.0, r.w * s.scale))
    };
    view! {
        box(
            class = "de-ov__label",
            style:left = move || slot().map(|s| format!("{}px", s.0)),
            style:top = move || slot().map(|s| format!("{}px", s.1)),
            style:width = move || slot().map(|s| format!("{}px", s.2)),
            attr:data-hovered = move || Some((desktop.hovered.get() == Some(app)).to_string()),
            on:click = move |ev| {
                ev.stop_propagation();
                desktop.pick(app);
            }
        ) {
            box(class = "de-ov__pill") { text {{move || window.title.get()}} }
        }
    }
}
