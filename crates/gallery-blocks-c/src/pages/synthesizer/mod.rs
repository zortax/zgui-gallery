//! The Synthesizer block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::synthesizer::SynthesizerProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/synthesizer.rs",
    "block/synth.rs",
    "block/sound.rs",
    "block/library.rs",
    "block/notes.rs",
    "block/engine.rs",
    "block/render.rs",
    "block/voice.rs",
    "block/dsp.rs",
    "block/envelope.rs",
    "block/keys.rs",
    "block/header_bar.rs",
    "block/preset_browser.rs",
    "block/preset_options.rs",
    "block/save_dialog.rs",
    "block/save_form.rs",
    "block/mod_matrix.rs",
    "block/matrix_panel.rs",
    "block/matrix_row.rs",
    "block/voice_counter.rs",
    "block/output_meter.rs",
    "block/osc_panel.rs",
    "block/wave_preview.rs",
    "block/choice_select.rs",
    "block/choice_options.rs",
    "block/filter_panel.rs",
    "block/filter_response.rs",
    "block/filter_point.rs",
    "block/envelope_panel.rs",
    "block/envelope_graph.rs",
    "block/envelope_point.rs",
    "block/envelope_readouts.rs",
    "block/playhead.rs",
    "block/lfo_panel.rs",
    "block/lfo_preview.rs",
    "block/fx_strip.rs",
    "block/fx_unit.rs",
    "block/scope.rs",
    "block/keyboard_panel.rs",
    "block/octave_control.rs",
    "block/piano.rs",
    "block/piano_key.rs",
    "block/knob.rs",
    "block/knob_face.rs",
    "block/pointer.rs",
    "block/param.rs",
    "block/format.rs",
    "block/kinds.rs",
    "block/patch.rs",
    "block/data.rs",
    "block/block.css",
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["A", "S", "D", "F", "G", "H", "J", "K"],
        action: "Plays the white keys from C to C. W, E, T, Y and U play the black keys.",
    },
    KeyDoc {
        keys: &["Z", "X"],
        action: "Shifts the keyboard an octave down or up (C2 to C4).",
    },
    KeyDoc {
        keys: &["Ctrl+S"],
        action: "Saves the sound as a new preset.",
    },
    KeyDoc {
        keys: &["↑", "↓", "PageUp", "PageDown"],
        action: "Steps a knob (finer with Shift, ten steps with the page keys). Moves an envelope \
                 or filter handle.",
    },
    KeyDoc {
        keys: &["Home", "End", "Delete"],
        action: "Sets a knob to its minimum, maximum or default.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Synthesizer",
            lead = "A synthesizer plug-in window with presets, two oscillators, a filter, \
                    envelopes, an LFO, effects, a modulation matrix and a playable keyboard.",
            trail = vec!["Blocks", "Media"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "780px") {
                Synthesizer()
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "dialog") {"Dialog"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "slider") {"Slider"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "kbd") {"Kbd"}
                }
                Prose(text = "Nothing makes sound. A voice engine running on `request_frame` \
                    simulates the voices to drive the scope, the meters and the envelope dots.")
            }
        }
    }
}
