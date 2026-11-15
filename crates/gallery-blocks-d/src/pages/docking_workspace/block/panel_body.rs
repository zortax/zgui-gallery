use zgui::prelude::*;
use zgui::{component, view};

use super::geometry::{Place, slot, z_frame};
use super::panel::PanelId;
use super::panel_content::PanelContentProps;
use super::workspace::Workspace;

/// One panel's content, placed over the frame of the stack it is a tab of, under that frame's
/// strip. It is mounted once and only ever moved: a tab behind another one is hidden in place,
/// and a closed panel keeps the place it had, so it reappears from there.
#[component]
pub fn PanelBody(ws: Workspace, panel: PanelId) -> impl IntoView {
    let dock = ws.dock;
    let last = StoredValue::new_local(None::<Place>);
    let found = move || {
        let found = dock.panel_place(panel);
        if let Some((place, _, _)) = found {
            last.set_value(Some(place));
        }
        found
    };
    let side = move |edge: usize| {
        let place = found()
            .map(|(place, _, _)| place)
            .or_else(|| last.get_value());
        place.map(|p| slot(p)[edge].clone())
    };
    let shown = move || found().is_some_and(|(_, active, _)| active);
    let on = |yes: bool| yes.then(|| "true".to_owned());

    view! {
        box(
            class = "dockw-slot dockw-body",
            style:left = move || side(0),
            style:top = move || side(1),
            style:width = move || side(2),
            style:height = move || side(3),
            style:z-index = move || found().map(|(_, _, layer)| (z_frame(layer) + 1).to_string()),
            attr:data-shown = move || on(shown()),
            attr:data-floating = move || on(found().is_some_and(|(place, _, _)| matches!(place, Place::Floating(_))))
        ) {
            box(
                class = "dockw-body__inner",
                a11y:role = {Role::TabPanel},
                a11y:label = panel.title(),
                on:pointer_down = move |_| dock.focus(panel)
            ) {
                PanelContent(ws = ws, panel = panel)
            }
        }
    }
}
