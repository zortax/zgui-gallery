use zgui::prelude::*;
use zgui::{component, view};

use super::format::{hertz, percent};
use super::param::Param;
use super::pointer::{flag, fraction, key_steps};
use super::synth::Synth;

/// The point on the response that is the filter: across is the cutoff, up is the resonance.
/// It is dragged with the pointer captured, nudged with the arrow keys (left and right move the
/// cutoff, up and down the resonance) and put back with a double-click. While it is held or
/// hovered, its values float beside it.
#[component]
pub fn FilterPoint(synth: Synth, plot: NodeRef) -> impl IntoView {
    let sound = synth.sound;
    let node = NodeRef::new();
    let dragging = RwSignal::new_local(false);
    let hovered = RwSignal::new_local(false);
    let x = move || Param::Cutoff.fraction(sound.get(Param::Cutoff));
    let y = move || sound.get(Param::Resonance) / 100.0;
    let readout = move || {
        format!(
            "{} · {}",
            hertz(sound.get(Param::Cutoff)),
            percent(sound.get(Param::Resonance))
        )
    };
    let stop = move || dragging.set(false);

    view! {
        control(
            node_ref = node,
            class = "syn-point syn-point--filter",
            tabindex = Focus::Sequential,
            style:left = move || Some(format!("{:.3}%", x() * 100.0)),
            style:top = move || Some(format!("{:.3}%", (1.0 - y()) * 100.0)),
            attr:data-active = move || flag(dragging.get() || hovered.get()),
            attr:data-flip = move || flag(x() > 0.62),
            a11y:role = {Role::Slider},
            a11y:label = "Cutoff and resonance",
            a11y:value = move || readout(),
            on:pointer_enter = move |_| hovered.set(true),
            on:pointer_leave = move |_| hovered.set(false),
            on:pointer_down = move |ev| {
                if !ev.primary {
                    return;
                }
                ev.capture_pointer();
                node.focus();
                dragging.set(true);
            },
            on:pointer_move = move |ev| {
                if !dragging.get_untracked() {
                    return;
                }
                if let Some((fx, fy)) = fraction(plot, ev.position.x.0, ev.position.y.0) {
                    sound.set(Param::Cutoff, Param::Cutoff.value_at(fx));
                    sound.set(Param::Resonance, ((1.0 - fy) * 100.0).round());
                }
            },
            on:pointer_up = move |ev| {
                if dragging.get_untracked() {
                    ev.release_pointer();
                    stop();
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                stop();
            },
            on:double_click = move |_| {
                sound.reset(Param::Cutoff);
                sound.reset(Param::Resonance);
            },
            on:key_down = move |ev| {
                let Some(steps) = key_steps(&ev.key, ev.modifiers) else { return };
                match &ev.key {
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight) => {
                        sound.nudge(Param::Cutoff, steps);
                    }
                    _ => sound.nudge(Param::Resonance, steps),
                }
                ev.prevent_default();
                ev.stop_propagation();
            }
        ) {
            text(class = "syn-point__readout", a11y:hidden = true) {{move || readout()}}
        }
    }
}
