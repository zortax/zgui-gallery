use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::choice_select::ChoiceSelectProps;
use super::format::signed;
use super::kinds::{Dest, Source};
use super::synth::Synth;

/// A row's height, in CSS pixels: what each slot of the list is moved by.
pub const ROW: f64 = 40.0;

/// One route: its source, its destination, its amount from −100 % to +100 %, and a button that
/// takes it out. Its slot follows its place in the list, so it slides when a row above it goes.
#[component]
pub fn MatrixRow(synth: Synth, id: u32) -> impl IntoView {
    let sound = synth.sound;
    let route = move || {
        sound
            .routes
            .with(|routes| routes.iter().find(|r| r.id == id).copied())
    };
    let slot = move || {
        sound
            .routes
            .with(|routes| routes.iter().position(|r| r.id == id))
            .unwrap_or(0)
    };
    let source = Binding::controlled(
        Signal::derive_local(move || route().map_or("", |r| r.source.key()).to_owned()),
        move |key: String| {
            if let Some(source) = Source::from_key(&key) {
                sound.edit_route(id, |r| r.source = source);
            }
        },
    );
    let dest = Binding::controlled(
        Signal::derive_local(move || route().map_or("", |r| r.dest.key()).to_owned()),
        move |key: String| {
            if let Some(dest) = Dest::from_key(&key) {
                sound.edit_route(id, |r| r.dest = dest);
            }
        },
    );
    let amount = Binding::controlled(
        Signal::derive_local(move || route().map_or(0.0, |r| r.amount)),
        move |value: f64| sound.edit_route(id, |r| r.amount = value),
    );

    view! {
        row(
            class = "syn-route",
            style:transform = move || Some(format!("translateY({}px)", slot() as f64 * ROW))
        ) {
            ChoiceSelect(
                value = source,
                options = Source::options,
                label = "Source",
                class = "syn-route__source"
            )
            box(class = "syn-route__arrow", a11y:hidden = true) {
                Lucide(icon = lucide::ARROW_RIGHT, size = IconSize::Sm)
            }
            ChoiceSelect(
                value = dest,
                options = Dest::options,
                label = "Destination",
                class = "syn-route__dest"
            )
            Slider(
                value = amount,
                min = -100.0,
                max = 100.0,
                step = 1.0,
                label = "Amount",
                class = "syn-route__amount"
            )
            text(class = "syn-route__value") {
                {move || signed(route().map_or(0.0, |r| r.amount), " %")}
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "syn-route__remove",
                a11y:label = "Remove route",
                on:click = move |_| sound.remove_route(id)
            ) {
                Lucide(icon = lucide::X, size = IconSize::Sm)
            }
        }
    }
}
