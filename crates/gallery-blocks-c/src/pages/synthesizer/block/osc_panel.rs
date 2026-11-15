use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::choice_select::{ChoiceSelectProps, bind};
use super::kinds::Wave;
use super::knob::KnobProps;
use super::param::{OscKnob, Param};
use super::pointer::flag;
use super::synth::Synth;
use super::wave_preview::WavePreviewProps;

/// One oscillator: its power switch and waveform, a drawing of the wave that follows every
/// knob, and eight knobs. The wavetable position applies only to the wavetable, so it is
/// disabled in place for the other waveforms.
#[component]
pub fn OscPanel(synth: Synth, osc: usize) -> impl IntoView {
    let sound = synth.sound;
    let name = ["OSC A", "OSC B"][osc];
    let on = sound.osc_on[osc];
    let not_table = Signal::derive_local(move || sound.waves[osc].get() != Wave::Wavetable);
    let knobs = OscKnob::ALL
        .map(|knob| {
            let disabled = if knob == OscKnob::Position {
                not_table
            } else {
                Signal::stored_local(false)
            };
            view! { Knob(synth = synth, param = Param::Osc(osc, knob), disabled = disabled) }
                .into_view()
        })
        .into_iter()
        .collect::<Vec<_>>();

    view! {
        column(
            class = "syn-panel syn-osc",
            attr:data-accent = ["a", "b"][osc],
            attr:data-off = move || flag(!on.get())
        ) {
            row(class = "syn-head") {
                Switch(checked = on, size = SwitchSize::Sm, a11y:label = format!("{name} on"))
                text(class = "syn-head__title") {{name}}
                ChoiceSelect(
                    value = bind(sound.waves[osc], Wave::key, Wave::from_key),
                    options = Wave::options,
                    label = format!("{name} waveform"),
                    class = "syn-head__select"
                )
            }
            WavePreview(synth = synth, osc = osc)
            box(class = "syn-osc__knobs") {
                {knobs}
            }
        }
    }
}
