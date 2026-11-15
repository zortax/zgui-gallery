use zgui::prelude::*;
use zgui::{component, view};

use super::desktop::Desktop;
use super::dock_item::DockItemViewProps;
use super::dock_layout::{self, DockItem};

/// The dock along the bottom: the applications, a divider, Trash and the overview.
///
/// The bar has one fixed width. While the pointer is over it, each icon grows by how near the
/// pointer is, with a transform only, so the bar keeps its width and nothing around it moves.
#[component]
pub fn Dock(desktop: Desktop) -> impl IntoView {
    let bar = NodeRef::new();
    let items = dock_layout::items()
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            let divider = (item == DockItem::Trash)
                .then(|| view! { box(class = "de-dock__divider", a11y:hidden = true) }.into_view());
            view! {
                {divider}
                DockItemView(desktop = desktop, item = item, index = index)
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    // Where the pointer is along the bar, measured against the bar's own box.
    let track = move |ev: &mut EventCx<'_, events::PointerMove>| {
        if !desktop.prefs.magnify.get_untracked() {
            return;
        }
        let scale = bar.scale();
        if let Some(b) = bar.window_bounds() {
            let x = (ev.position.x.0 * scale - b.origin.x.0) / scale;
            desktop.dock_pointer.set(Some(x));
        }
    };

    view! {
        // A full-width row that centres the bar. It passes presses through, as it would in a
        // browser, because it is invisible and lies over the bottom of the windows.
        row(class = "de-dock-row") {
            row(
                node_ref = bar,
                class = "de-dock",
                style:width = format!("{}px", dock_layout::WIDTH),
                a11y:role = {Role::Toolbar},
                a11y:label = "Dock",
                on:pointer_move = track,
                on:pointer_leave = move |_| desktop.dock_pointer.set(None)
            ) {
                {items}
            }
        }
    }
}
