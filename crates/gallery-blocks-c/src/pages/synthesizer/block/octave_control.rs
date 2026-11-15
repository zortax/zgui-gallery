use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::notes::{OCTAVES, name};
use super::synth::Synth;

/// Where the computer keyboard plays: the octave its A–K row covers, moved with Z and X or the
/// two buttons. At either end the button that cannot go further is disabled, not hidden.
#[component]
pub fn OctaveControl(synth: Synth) -> impl IntoView {
    let octave = synth.keys.octave;
    let range = move || {
        let base = synth.base_note();
        format!("{}–{}", name(base), name(base + 12))
    };
    view! {
        column(class = "syn-octave") {
            text(class = "syn-octave__label") {"Computer keys"}
            row(class = "syn-octave__row") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    class = "syn-octave__down",
                    a11y:label = "Octave down",
                    disabled = Signal::derive_local(move || octave.get() <= OCTAVES.0),
                    on:click = move |_| synth.shift_octave(-1)
                ) {
                    Lucide(icon = lucide::CHEVRON_LEFT, size = IconSize::Sm)
                }
                text(class = "syn-octave__range") {{move || range()}}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    class = "syn-octave__up",
                    a11y:label = "Octave up",
                    disabled = Signal::derive_local(move || octave.get() >= OCTAVES.1),
                    on:click = move |_| synth.shift_octave(1)
                ) {
                    Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm)
                }
            }
            row(class = "syn-octave__hint") {
                KbdGroup { Kbd {"A"} "–" Kbd {"K"} }
                text {"play"}
            }
            row(class = "syn-octave__hint") {
                KbdGroup { Kbd {"Z"} Kbd {"X"} }
                text {"octave"}
            }
        }
    }
}
