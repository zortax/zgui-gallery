use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::envelope_panel::EnvelopePanelProps;
use super::filter_panel::FilterPanelProps;
use super::fx_strip::FxStripProps;
use super::header_bar::HeaderBarProps;
use super::keyboard_panel::KeyboardPanelProps;
use super::keys;
use super::lfo_panel::LfoPanelProps;
use super::osc_panel::OscPanelProps;
use super::scope::ScopeProps;
use super::synth::Synth;

/// A software synthesizer's plug-in window: the preset browser and the output along the top,
/// two oscillators, a filter, two envelopes and an LFO, the effects and a scope, and a keyboard
/// to play it with, from the pointer or the computer's keys.
#[component]
pub fn Synthesizer() -> impl IntoView {
    install_stylesheet("block-synthesizer", include_str!("block.css"));
    let synth = Synth::new();

    // The keys reach the synth from anywhere inside it, and from the window while nothing has
    // focus.
    let root = NodeRef::new();
    let shortcut = StoredValue::new_local(None);
    let register = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(move || drop(register));

    // A key let go of while the keyboard is elsewhere never reaches the synth, so the notes the
    // computer keys hold stop when focus moves to something outside it or the window loses the
    // keyboard. While nothing has focus, the keys still come here through the shortcut.
    let focused = focused_node();
    let window_focused = try_use_window().map(|window| window.focused());
    let release = RenderEffect::new(move |_| {
        let away = focused.get().is_some_and(|node| !root.contains(node));
        let blurred = window_focused.is_some_and(|focused| !focused.get());
        if away || blurred {
            synth.release_typed();
        }
    });
    on_cleanup_local(move || drop(release));

    view! {
        column(
            node_ref = root,
            class = "syn",
            on:key_down = move |ev| keys::down(synth, ev),
            on:key_up = move |ev| keys::up(synth, ev)
        ) {
            HeaderBar(synth = synth)
            box(class = "syn__body") {
                OscPanel(synth = synth, osc = 0)
                OscPanel(synth = synth, osc = 1)
                FilterPanel(synth = synth)
                EnvelopePanel(synth = synth, env = 0)
                EnvelopePanel(synth = synth, env = 1)
                LfoPanel(synth = synth)
                FxStrip(synth = synth)
                Scope(synth = synth)
                KeyboardPanel(synth = synth)
            }
        }
    }
}
