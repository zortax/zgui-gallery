use zgui::prelude::*;
use zgui::{component, view};

use super::data::TEMPO;
use super::mixer::Mixer;
use super::pointer::{key_steps, wheel_steps};
use super::transport::TEMPO_RANGE;

/// How many BPM one CSS pixel of drag is worth.
const PER_PIXEL: f64 = 0.25;

/// The tempo, which scrubs: drag it up or down (Shift for hundredths), turn the wheel over it,
/// or use the arrows; a double-click puts it back. The value has a fixed format and slot, so
/// 98.50 and 124.00 take the same room.
#[component]
pub fn TempoField(mixer: Mixer) -> impl IntoView {
    let transport = mixer.transport;
    let node = NodeRef::new();
    let grab = StoredValue::new_local(None::<(f32, f64)>);
    let scrubbing = RwSignal::new_local(false);
    view! {
        row(class = "mx-tempo") {
            control(
                node_ref = node,
                class = "mx-tempo__value",
                tabindex = Focus::Sequential,
                attr:data-scrubbing = move || scrubbing.get().then(|| "true".to_owned()),
                a11y:role = {Role::SpinButton},
                a11y:label = "Tempo",
                a11y:numeric_value = move || transport.tempo.get(),
                on:pointer_down = move |ev| {
                    if ev.primary {
                        ev.capture_pointer();
                        node.focus();
                        grab.set_value(Some((ev.position.y.0, transport.tempo.get_untracked())));
                        scrubbing.set(true);
                    }
                },
                on:pointer_move = move |ev| {
                    let Some((last, bpm)) = grab.get_value() else { return };
                    let fine = if ev.modifiers.shift() { 0.04 } else { 1.0 };
                    let bpm = (bpm + f64::from(last - ev.position.y.0) * PER_PIXEL * fine)
                        .clamp(TEMPO_RANGE.0, TEMPO_RANGE.1);
                    grab.set_value(Some((ev.position.y.0, bpm)));
                    transport.set_tempo(bpm);
                },
                on:pointer_up = move |ev| {
                    if grab.get_value().is_some() {
                        ev.release_pointer();
                        grab.set_value(None);
                        scrubbing.set(false);
                    }
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    grab.set_value(None);
                    scrubbing.set(false);
                },
                on:double_click = move |_| transport.set_tempo(TEMPO),
                on:wheel = move |ev| {
                    let steps = wheel_steps(ev.delta, ev.modifiers);
                    if steps != 0.0 {
                        ev.prevent_default();
                        transport.set_tempo(transport.tempo.get_untracked() + steps);
                    }
                },
                on:key_down = move |ev| {
                    let Some(steps) = key_steps(&ev.key, ev.modifiers) else { return };
                    ev.prevent_default();
                    ev.stop_propagation();
                    transport.set_tempo(transport.tempo.get_untracked() + steps);
                }
            ) {
                {move || format!("{:.2}", transport.tempo.get())}
            }
            column(class = "mx-tempo__units") {
                text(class = "mx-tempo__bpm") {"BPM"}
                text(class = "mx-tempo__signature") {"4/4"}
            }
        }
    }
}
