use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::ACCENTS;
use super::desktop::Desktop;

/// One accent colour: a round swatch with a tick when chosen. The tick is always there and
/// only fades, so choosing never changes the swatch's size.
#[component]
pub fn AccentSwatch(desktop: Desktop, index: usize) -> impl IntoView {
    let accent = &ACCENTS[index];
    let chosen = move || desktop.prefs.accent.get() == index;

    view! {
        control(
            class = "de-swatch",
            tabindex = Focus::Sequential,
            style:background-color = accent.color.map(str::to_owned),
            attr:data-theme = accent.color.is_none().then(|| "true".to_owned()),
            attr:data-chosen = move || Some(chosen().to_string()),
            a11y:role = {Role::RadioButton},
            a11y:label = accent.name,
            a11y:toggled_on = chosen,
            on:click = move |_| desktop.prefs.accent.set(index)
        ) {
            box(class = "de-swatch__tick") { Lucide(icon = lucide::CHECK, size = IconSize::Sm) }
        }
    }
}
