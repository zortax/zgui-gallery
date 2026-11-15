use zgui::prelude::*;
use zgui::{component, view};

use super::envelope::{Adsr, SPAN, time};
use super::param::{Param, Stage};
use super::pointer::{flag, fraction, key_steps};
use super::synth::Synth;

/// One handle of an envelope: the end of the attack (dragged across), the end of the decay
/// (across for the decay, up and down for the sustain) or the end of the release (across). The
/// pointer is captured for the drag, the arrow keys nudge it and a double-click puts its stage
/// back.
#[component]
pub fn EnvelopePoint(
    synth: Synth,
    env: usize,
    stage: Stage,
    plot: NodeRef,
    active: RwSignal<Option<Stage>, LocalStorage>,
) -> impl IntoView {
    let sound = synth.sound;
    let node = NodeRef::new();
    let dragging = RwSignal::new_local(false);
    let time_param = Param::Env(env, stage);
    let sustain = Param::Env(env, Stage::Sustain);
    let place = move || {
        let adsr = Adsr::of(sound, env);
        let c = adsr.corners();
        match stage {
            Stage::Attack => (c.peak, 1.0),
            Stage::Decay => (c.knee, adsr.sustain),
            _ => (c.end, 0.0),
        }
    };
    let drag_to = move |fx: f64, fy: f64| {
        let c = Adsr::of(sound, env).corners();
        let (start, span) = match stage {
            Stage::Attack => (0.0, SPAN[0]),
            Stage::Decay => (c.peak, SPAN[1]),
            _ => (c.hold, SPAN[2]),
        };
        sound.set(time_param, time(stage, (fx - start) / span));
        if stage == Stage::Decay {
            sound.set(sustain, ((1.0 - fy) * 100.0).round());
        }
    };
    let name = match stage {
        Stage::Attack => "Attack",
        Stage::Decay => "Decay and sustain",
        _ => "Release",
    };

    view! {
        control(
            node_ref = node,
            class = "syn-point",
            tabindex = Focus::Sequential,
            style:left = move || Some(format!("{:.3}%", place().0 * 100.0)),
            style:top = move || Some(format!("{:.3}%", (1.0 - place().1) * 100.0)),
            attr:data-active = move || flag(active.get() == Some(stage)),
            a11y:role = {Role::Slider},
            a11y:label = name,
            a11y:numeric_value = move || sound.get(time_param),
            on:pointer_enter = move |_| active.set(Some(stage)),
            on:pointer_leave = move |_| {
                if !dragging.get_untracked() {
                    active.set(None);
                }
            },
            on:pointer_down = move |ev| {
                if !ev.primary {
                    return;
                }
                ev.capture_pointer();
                node.focus();
                dragging.set(true);
                active.set(Some(stage));
            },
            on:pointer_move = move |ev| {
                if !dragging.get_untracked() {
                    return;
                }
                if let Some((fx, fy)) = fraction(plot, ev.position.x.0, ev.position.y.0) {
                    drag_to(fx, fy);
                }
            },
            on:pointer_up = move |ev| {
                if dragging.get_untracked() {
                    ev.release_pointer();
                    dragging.set(false);
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                dragging.set(false);
                active.set(None);
            },
            on:double_click = move |_| {
                sound.reset(time_param);
                if stage == Stage::Decay {
                    sound.reset(sustain);
                }
            },
            on:focus_in = move |_| active.set(Some(stage)),
            on:focus_out = move |_| active.set(None),
            on:key_down = move |ev| {
                let Some(steps) = key_steps(&ev.key, ev.modifiers) else { return };
                let vertical = matches!(
                    ev.key,
                    Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown)
                );
                if stage == Stage::Decay && vertical {
                    sound.nudge(sustain, steps);
                } else {
                    sound.nudge(time_param, steps);
                }
                ev.prevent_default();
                ev.stop_propagation();
            }
        )
    }
}
