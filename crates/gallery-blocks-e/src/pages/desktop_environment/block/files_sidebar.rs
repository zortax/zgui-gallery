use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::desktop::Desktop;
use super::places::Place;

/// The places down the left of Files. The current one is filled, never marked with a bar.
#[component]
pub fn FilesSidebar(desktop: Desktop) -> impl IntoView {
    let rows = Place::SIDEBAR
        .into_iter()
        .map(|place| {
            let current = move || desktop.place.get() == place;
            view! {
                control(
                    class = "de-files__place",
                    tabindex = Focus::Sequential,
                    attr:data-current = move || Some(current().to_string()),
                    a11y:role = {Role::Button},
                    a11y:label = place.name(),
                    a11y:selected = current,
                    on:click = move |_| desktop.place.set(place)
                ) {
                    Lucide(icon = place.icon(), size = IconSize::Sm)
                    text(class = "de-files__place-name") {{place.name()}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "de-files__side", a11y:role = {Role::Navigation}, a11y:label = "Places") {
            {rows}
        }
    }
}
