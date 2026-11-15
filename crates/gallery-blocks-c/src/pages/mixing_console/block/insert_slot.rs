use zgui::prelude::*;
use zgui::{component, view};

use super::mixer::Mixer;

/// One insert slot in a strip: a light that shows whether the plug-in is running, and its
/// name, or a dash when the slot is empty. A bypassed plug-in keeps its place, dimmed.
#[component]
pub fn InsertSlot(mixer: Mixer, channel: usize, index: usize) -> impl IntoView {
    let insert = move || {
        mixer
            .channel(channel)
            .inserts
            .with(|inserts| inserts.get(index).copied())
    };
    let state = move || {
        Some(
            match insert() {
                None => "empty",
                Some(insert) if insert.bypassed => "bypassed",
                Some(_) => "on",
            }
            .to_owned(),
        )
    };
    view! {
        row(class = "mx-slot", attr:data-state = state) {
            box(class = "mx-slot__light")
            text(class = "mx-slot__name") {
                {move || insert().map_or("—", |insert| insert.plugin.name())}
            }
        }
    }
}
