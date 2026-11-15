use zgui::prelude::*;
use zgui::{component, view};

use super::desktop::{Desktop, WORKSPACES};

/// The overview button. Its dots are the workspaces, the current one drawn long; the button
/// keeps one width whichever it is, because one dot is always the long one.
#[component]
pub fn ActivitiesButton(desktop: Desktop) -> impl IntoView {
    let dots = (0..WORKSPACES)
        .map(|n| {
            let current = move || (desktop.workspace.get() == n).then(|| "true".to_owned());
            view! { box(class = "de-activities__dot", attr:data-current = current) }.into_view()
        })
        .collect::<Vec<_>>();
    let label = move || {
        format!(
            "Activities, workspace {} of {WORKSPACES}",
            desktop.workspace.get() + 1
        )
    };

    view! {
        control(
            class = "de-activities",
            tabindex = Focus::Sequential,
            attr:data-on = move || Some(desktop.overview.get().to_string()),
            a11y:role = {Role::Button},
            a11y:label = label,
            a11y:toggled_on = move || desktop.overview.get(),
            on:click = move |_| desktop.toggle_overview()
        ) {
            row(class = "de-activities__dots") {{dots}}
        }
    }
}
