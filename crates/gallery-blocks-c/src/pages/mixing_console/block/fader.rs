use zgui::prelude::*;
use zgui::{component, view};

use super::mixer::Mixer;
use super::pointer::{css_height, height_fraction, key_steps, wheel_steps};
use super::taper::{self, MAX_DB, MIN_DB};

/// Half the cap's height, in CSS pixels: a press this close to the cap's centre picks the cap
/// up instead of jumping it there.
const GRIP: f64 = 14.0;

/// A channel's volume fader: a groove and a cap that travels along it by the fader law.
///
/// zgui-ui's `Slider` is horizontal, so this one is built from a `control`. A press on the cap
/// picks it up where it is; a press beside it jumps the cap there first. Either way the pointer
/// is captured, so the drag keeps going past the strip, and released on the way up. Shift drags
/// at a quarter of the speed. The arrows, the page keys and the wheel move it in steps, and a
/// double-click puts it back at unity. A fader in a selection of several moves the whole
/// selection by the same amount.
#[component]
pub fn Fader(mixer: Mixer, channel: usize) -> impl IntoView {
    let node = NodeRef::new();
    let travel = NodeRef::new();
    // The last pointer height seen in the drag, and where along the travel it has taken the cap.
    let grab = StoredValue::new_local(None::<(f32, f64)>);
    let gain = mixer.channel(channel).gain;
    let position = move || taper::position(gain.get());
    let moving = move || mixer.adjusting.get().contains(channel);
    let release = move |ev: &mut EventCx<'_, events::PointerUp>| {
        if grab.get_value().is_some() {
            ev.release_pointer();
            grab.set_value(None);
            mixer.end_gain();
        }
    };

    view! {
        control(
            node_ref = node,
            class = "mx-fader",
            tabindex = Focus::Sequential,
            attr:data-moving = move || moving().then(|| "true".to_owned()),
            a11y:role = {Role::Slider},
            a11y:label = format!("{} volume", mixer.track(channel).name),
            a11y:numeric_value = move || gain.get(),
            on:pointer_down = move |ev| {
                if !ev.primary {
                    return;
                }
                let Some(at) = height_fraction(travel, ev.position.y.0) else { return };
                let now = taper::position(gain.get_untracked());
                let near = (at - now).abs() * css_height(travel) <= GRIP;
                ev.capture_pointer();
                node.focus();
                mixer.begin_gain(channel);
                let start = if near { now } else { at };
                if !near {
                    mixer.drag_gain(channel, taper::level(at));
                }
                grab.set_value(Some((ev.position.y.0, start)));
            },
            on:pointer_move = move |ev| {
                let Some((last, along)) = grab.get_value() else { return };
                let fine = if ev.modifiers.shift() { 0.25 } else { 1.0 };
                let moved = f64::from(last - ev.position.y.0) / css_height(travel) * fine;
                let along = (along + moved).clamp(0.0, 1.0);
                grab.set_value(Some((ev.position.y.0, along)));
                mixer.drag_gain(channel, taper::level(along));
            },
            on:pointer_up = release,
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                grab.set_value(None);
                mixer.end_gain();
            },
            on:double_click = move |_| mixer.reset_gain(channel),
            on:wheel = move |ev| {
                let steps = wheel_steps(ev.delta, ev.modifiers);
                if steps != 0.0 {
                    ev.prevent_default();
                    mixer.nudge_gain(channel, steps);
                }
            },
            on:key_down = move |ev| {
                match &ev.key {
                    Key::Named(NamedKey::Home) => mixer.set_gain(channel, MAX_DB),
                    Key::Named(NamedKey::End) => mixer.set_gain(channel, MIN_DB),
                    Key::Named(NamedKey::Delete | NamedKey::Backspace) => mixer.reset_gain(channel),
                    key => {
                        let Some(steps) = key_steps(key, ev.modifiers) else { return };
                        mixer.nudge_gain(channel, steps);
                    }
                }
                ev.prevent_default();
                ev.stop_propagation();
            }
        ) {
            box(node_ref = travel, class = "mx-fader__travel") {
                box(class = "mx-fader__groove")
                // The carriage is as tall as the travel and is moved by `transform`, so the cap
                // on its top edge never lays anything out again.
                box(
                    class = "mx-fader__carriage",
                    style:transform = move || {
                        Some(format!("translateY({:.3}%)", (1.0 - position()) * 100.0))
                    }
                ) {
                    box(class = "mx-fader__cap") {
                        box(class = "mx-fader__line")
                    }
                }
            }
        }
    }
}
