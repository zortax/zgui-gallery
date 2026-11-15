use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::*;

use super::apps::App;
use super::desktop::Desktop;
use super::switcher_card::SwitcherCardProps;

/// The switcher's panel, centred over a scrim that cancels it when pressed. Each window is a
/// card with its chrome drawn small, most recently used first; the chosen card is
/// highlighted, and pressing a card brings that window forward.
#[component]
pub fn SwitcherPanel(desktop: Desktop, surface: NodeRef) -> impl IntoView {
    let presence = use_presence();
    let switcher = desktop.switcher;
    let cards = move || {
        switcher
            .order
            .get()
            .into_iter()
            .enumerate()
            .collect::<Vec<_>>()
    };

    view! {
        box(
            node_ref = surface,
            class = "de-switcher",
            attr:data-presence = move || presence.map(|p| p.state_name().to_owned()),
            on:click = move |_| switcher.cancel()
        ) {
            row(class = "de-switcher__panel", a11y:role = {Role::ListBox}, a11y:label = "Windows") {
                for card in move || cards(), key = |card: &(usize, App)| *card {
                    SwitcherCard(desktop = desktop, index = card.0, app = card.1)
                }
            }
        }
    }
}
