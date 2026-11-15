//! The Mixing Console block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::mixing_console::MixingConsoleProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/mixing_console.rs",
    "block/mixer.rs",
    "block/editing.rs",
    "block/rack.rs",
    "block/engine.rs",
    "block/patterns.rs",
    "block/channel.rs",
    "block/transport.rs",
    "block/selection.rs",
    "block/keys.rs",
    "block/transport_bar.rs",
    "block/transport_buttons.rs",
    "block/counter.rs",
    "block/tempo_field.rs",
    "block/cpu_meter.rs",
    "block/strips_pane.rs",
    "block/channel_strip.rs",
    "block/strip_header.rs",
    "block/route_select.rs",
    "block/route_options.rs",
    "block/insert_slots.rs",
    "block/insert_slot.rs",
    "block/effects_rack.rs",
    "block/rack_row.rs",
    "block/plugin_picker.rs",
    "block/send_knobs.rs",
    "block/knob.rs",
    "block/knob_face.rs",
    "block/fader_section.rs",
    "block/fader.rs",
    "block/db_scale.rs",
    "block/level_meter.rs",
    "block/meter_bar.rs",
    "block/clip_light.rs",
    "block/strip_readouts.rs",
    "block/strip_buttons.rs",
    "block/strip_toggle.rs",
    "block/master_section.rs",
    "block/master_stats.rs",
    "block/master_buttons.rs",
    "block/gain_reduction.rs",
    "block/status_bar.rs",
    "block/pointer.rs",
    "block/taper.rs",
    "block/param.rs",
    "block/plugin.rs",
    "block/data.rs",
    "block/block.css",
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Space"],
        action: "Plays or stops the transport.",
    },
    KeyDoc {
        keys: &["Home"],
        action: "Goes to the start of the loop or song. On a fader, sets +6 dB.",
    },
    KeyDoc {
        keys: &["R", "L"],
        action: "Turns record or the loop on or off.",
    },
    KeyDoc {
        keys: &["M", "S"],
        action: "Mutes or solos the selected strips. Alt+S clears all solos.",
    },
    KeyDoc {
        keys: &["Ctrl+A", "Escape"],
        action: "Selects all track strips, or none.",
    },
    KeyDoc {
        keys: &["↑", "↓", "PageUp", "PageDown"],
        action: "Moves a fader and its selection by 1 dB, 6 dB with the page keys or 0.1 dB with \
                 Shift. Steps a knob or the tempo.",
    },
    KeyDoc {
        keys: &["End", "Delete"],
        action: "Sets a fader to −∞ or back to unity.",
    },
    KeyDoc {
        keys: &["Ctrl+Backspace"],
        action: "Resets every meter's peak and clip light.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Mixing Console",
            lead = "A mixer with nine channel strips, an effects rack, a master bus with a limiter \
                    and a transport that drives the meters.",
            trail = vec!["Blocks", "Media"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                MixingConsole()
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "tooltip") {"Tooltip"}
                }
                Prose(text = "Nothing makes sound. A `request_frame` loop plays a fake song \
                    through the faders, pans and sends to drive the meters, and stops once \
                    playback ends and the meters have fallen.")
            }
        }
    }
}
