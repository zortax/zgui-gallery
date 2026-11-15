use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::mixer::Mixer;

/// The height of one slot in the rack, in CSS pixels, which is also how far a row slides when
/// it moves one slot.
pub const ROW: f64 = 44.0;

/// One plug-in in the rack: its slot, a power button that bypasses it, its name, and buttons
/// that move it up or down the chain or take it out. Moving disables at the ends of the chain
/// rather than disappearing.
#[component]
pub fn RackRow(mixer: Mixer, channel: usize, id: u32) -> impl IntoView {
    let insert = move || {
        mixer
            .channel(channel)
            .inserts
            .with(|inserts| inserts.iter().find(|insert| insert.id == id).copied())
    };
    let slot = move || mixer.slot_of(channel, id).unwrap_or(0);
    let last = move || {
        mixer
            .channel(channel)
            .inserts
            .with(Vec::len)
            .saturating_sub(1)
    };
    let plugin = move || insert().map(|insert| insert.plugin);
    let bypassed = move || insert().is_some_and(|insert| insert.bypassed);
    let name = move || plugin().map_or("", |plugin| plugin.name());
    let icon = insert().map_or(lucide::PLUG, |insert| insert.plugin.icon());

    view! {
        row(
            class = "mx-rack-row",
            attr:data-bypassed = move || bypassed().then(|| "true".to_owned()),
            style:transform = move || Some(format!("translateY({}px)", slot() as f64 * ROW))
        ) {
            text(class = "mx-rack-row__number") {{move || format!("{}", slot() + 1)}}
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "mx-rack-row__power",
                a11y:label = move || format!("Bypass {}", name()),
                a11y:toggled_on = move || bypassed(),
                on:click = move |_| mixer.toggle_bypass(channel, id)
            ) {
                Lucide(icon = lucide::POWER, size = IconSize::Sm)
            }
            box(class = "mx-rack-row__icon") {
                Lucide(icon = icon, size = IconSize::Sm)
            }
            column(class = "mx-rack-row__text") {
                text(class = "mx-rack-row__name") {{move || name()}}
                text(class = "mx-rack-row__kind") {
                    {move || {
                        let kind = plugin().map_or("", |plugin| plugin.kind());
                        if bypassed() { format!("{kind} · bypassed") } else { kind.to_owned() }
                    }}
                }
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "mx-rack-row__up",
                a11y:label = move || format!("Move {} up", name()),
                disabled = Signal::derive_local(move || slot() == 0),
                on:click = move |_| mixer.move_insert(channel, id, -1)
            ) {
                Lucide(icon = lucide::CHEVRON_UP, size = IconSize::Sm)
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "mx-rack-row__down",
                a11y:label = move || format!("Move {} down", name()),
                disabled = Signal::derive_local(move || slot() >= last()),
                on:click = move |_| mixer.move_insert(channel, id, 1)
            ) {
                Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm)
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "mx-rack-row__remove",
                a11y:label = move || format!("Remove {}", name()),
                on:click = move |_| mixer.remove_insert(channel, id)
            ) {
                Lucide(icon = lucide::X, size = IconSize::Sm)
            }
        }
    }
}
