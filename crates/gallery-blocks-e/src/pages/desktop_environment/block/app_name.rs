use zgui::prelude::*;
use zgui::{component, view};

use super::apps::{APPS, App};
use super::desktop::Desktop;

/// The application in front, beside the overview button. Every name sits in one grid cell and
/// only the current one shows, so the slot is as wide as the longest and focusing another
/// window changes the word in place.
#[component]
pub fn AppName(desktop: Desktop) -> impl IntoView {
    let names = std::iter::once(None)
        .chain(APPS.into_iter().map(Some))
        .map(|app: Option<App>| {
            let shown = move || Some((desktop.focused() == app).to_string());
            let name = app.map_or("Desktop", App::name);
            view! {
                box(class = "de-appname__name", attr:data-shown = shown) { text {{name}} }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let label = move || desktop.focused().map_or("Desktop", App::name).to_owned();

    view! {
        stack(class = "de-appname", a11y:role = {Role::Status}, a11y:label = label) {
            {names}
        }
    }
}
