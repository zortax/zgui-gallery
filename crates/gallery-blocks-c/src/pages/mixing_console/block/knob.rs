use zgui::prelude::*;
use zgui::{component, view};

use super::knob_face::KnobFaceProps;
use super::mixer::Mixer;
use super::param::Param;
use super::pointer::{key_steps, wheel_steps};

/// How far the pointer travels to turn a knob from stop to stop, in CSS pixels.
const SWEEP: f64 = 160.0;

/// A rotary knob for a pan or a send, with its value under it in a slot of fixed width.
///
/// Knobs turn by dragging up and down, as on most mixers: the pointer is captured on the press
/// and released on the way up, and Shift turns ten times finer. The arrows and the wheel step
/// it; a double-click on the knob or its readout puts it back.
#[component]
pub fn Knob(
    mixer: Mixer,
    param: Param,
    /// What a reader hears it called.
    #[prop(into)]
    label: String,
    /// A short caption over the knob, such as the send's letter.
    #[prop(optional)]
    caption: Option<&'static str>,
    /// Knobs that do not apply to the channel stay in place, disabled.
    #[prop(default = false)]
    disabled: bool,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    let node = NodeRef::new();
    // The last pointer height seen in the drag, and the knob's fraction so far.
    let grab = StoredValue::new_local(None::<(f32, f64)>);
    let turning = RwSignal::new_local(false);
    let value = move || mixer.value(param);
    let end = move || {
        grab.set_value(None);
        turning.set(false);
    };

    view! {
        column(
            class = "mx-knob",
            class = class,
            attr:data-disabled = move || disabled.then(|| "true".to_owned())
        ) {
            {caption.map(|caption| {
                view! { text(class = "mx-knob__caption") {{caption}} }.into_view()
            })}
            control(
                node_ref = node,
                class = "mx-knob__control",
                tabindex = Focus::Sequential,
                // A disabled state also takes the knob out of the focus order.
                state:disabled = disabled,
                a11y:disabled = disabled,
                attr:data-turning = move || turning.get().then(|| "true".to_owned()),
                a11y:role = {Role::Slider},
                a11y:label = label,
                a11y:numeric_value = move || value(),
                on:pointer_down = move |ev| {
                    if disabled || !ev.primary {
                        return;
                    }
                    ev.capture_pointer();
                    node.focus();
                    let at = param.fraction(mixer.value_untracked(param));
                    grab.set_value(Some((ev.position.y.0, at)));
                    turning.set(true);
                },
                on:pointer_move = move |ev| {
                    let Some((last, at)) = grab.get_value() else { return };
                    let fine = if ev.modifiers.shift() { 0.1 } else { 1.0 };
                    let moved = f64::from(last - ev.position.y.0) / SWEEP * fine;
                    let at = (at + moved).clamp(0.0, 1.0);
                    grab.set_value(Some((ev.position.y.0, at)));
                    mixer.set(param, param.value_at(at));
                },
                on:pointer_up = move |ev| {
                    if grab.get_value().is_some() {
                        ev.release_pointer();
                        end();
                    }
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    end();
                },
                on:double_click = move |_| {
                    if !disabled {
                        mixer.reset(param);
                    }
                },
                on:wheel = move |ev| {
                    let steps = wheel_steps(ev.delta, ev.modifiers);
                    if !disabled && steps != 0.0 {
                        ev.prevent_default();
                        mixer.step(param, steps);
                    }
                },
                on:key_down = move |ev| {
                    if disabled {
                        return;
                    }
                    match &ev.key {
                        Key::Named(NamedKey::Delete | NamedKey::Backspace) => mixer.reset(param),
                        key => {
                            let Some(steps) = key_steps(key, ev.modifiers) else { return };
                            mixer.step(param, steps);
                        }
                    }
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            ) {
                KnobFace(mixer = mixer, param = param)
            }
            box(
                class = "mx-knob__value",
                a11y:hidden = true,
                on:double_click = move |_| {
                    if !disabled {
                        mixer.reset(param);
                    }
                }
            ) {
                {move || param.format(value())}
            }
        }
    }
}
