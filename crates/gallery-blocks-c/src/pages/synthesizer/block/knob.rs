use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::format::format;
use super::knob_face::KnobFaceProps;
use super::param::Param;
use super::pointer::{flag, key_steps, wheel_steps};
use super::synth::Synth;

/// How far the pointer travels to turn a knob from stop to stop, in CSS pixels.
const SWEEP: f64 = 180.0;

/// A rotary knob: its caption, the knob, and its value in a slot of fixed width under it.
///
/// It turns by dragging up and down: the pointer is captured on the press and released on the
/// way up, and Shift turns ten times finer. The wheel and the arrow keys step it, Page Up and
/// Page Down take ten steps, Home and End go to the stops, and a double-click on the knob or on
/// its readout, or Delete, puts it back. The tooltip names the parameter in full.
#[component]
pub fn Knob(
    synth: Synth,
    param: Param,
    /// A knob that does not apply right now stays in place, disabled.
    #[prop(into, default = Signal::stored_local(false))]
    disabled: Signal<bool, LocalStorage>,
    /// Caption and readout beside the knob instead of above and below it.
    #[prop(default = false)]
    inline: bool,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    let sound = synth.sound;
    let spec = param.spec();
    let title = param.title();
    let label = title.clone();
    let node = NodeRef::new();
    // The last pointer height seen in the drag, and the knob's travel so far. The travel is
    // kept apart from the value, so a stepped knob moves smoothly between its steps.
    let grab = StoredValue::new_local(None::<(f32, f64)>);
    let turning = RwSignal::new_local(false);
    let readout = move || format(param, sound.get(param), sound.sync.get());
    let end = move || {
        grab.set_value(None);
        turning.set(false);
    };
    let reset = move || {
        if !disabled.get_untracked() {
            sound.reset(param);
        }
    };

    view! {
        box(
            class = "syn-knob",
            class = class,
            attr:data-layout = move || inline.then(|| "inline".to_owned()),
            attr:data-disabled = move || flag(disabled.get())
        ) {
            text(class = "syn-knob__caption") {{spec.short}}
            Tooltip {
                TooltipTrigger(class = "syn-knob__trigger") {
                    control(
                        node_ref = node,
                        class = "syn-knob__control",
                        tabindex = Focus::Sequential,
                        state:disabled = move || disabled.get(),
                        a11y:disabled = move || disabled.get(),
                        attr:data-turning = move || flag(turning.get()),
                        a11y:role = {Role::Slider},
                        a11y:label = label,
                        a11y:numeric_value = move || sound.get(param),
                        on:pointer_down = move |ev| {
                            if disabled.get_untracked() || !ev.primary {
                                return;
                            }
                            ev.capture_pointer();
                            node.focus();
                            let at = param.fraction(sound.get_untracked(param));
                            grab.set_value(Some((ev.position.y.0, at)));
                            turning.set(true);
                        },
                        on:pointer_move = move |ev| {
                            let Some((last, at)) = grab.get_value() else { return };
                            let fine = if ev.modifiers.shift() { 0.1 } else { 1.0 };
                            let moved = f64::from(last - ev.position.y.0) / SWEEP * fine;
                            let at = (at + moved).clamp(0.0, 1.0);
                            grab.set_value(Some((ev.position.y.0, at)));
                            sound.set(param, param.value_at(at));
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
                        on:double_click = move |_| reset(),
                        on:wheel = move |ev| {
                            let steps = wheel_steps(ev.delta, ev.modifiers);
                            if !disabled.get_untracked() && steps != 0.0 {
                                ev.prevent_default();
                                sound.nudge(param, steps);
                            }
                        },
                        on:key_down = move |ev| {
                            if disabled.get_untracked() {
                                return;
                            }
                            match &ev.key {
                                Key::Named(NamedKey::Delete | NamedKey::Backspace) => reset(),
                                Key::Named(NamedKey::Home) => sound.set(param, spec.min),
                                Key::Named(NamedKey::End) => sound.set(param, spec.max),
                                key => {
                                    let Some(steps) = key_steps(key, ev.modifiers) else { return };
                                    sound.nudge(param, steps);
                                }
                            }
                            ev.prevent_default();
                            ev.stop_propagation();
                        }
                    ) {
                        KnobFace(synth = synth, param = param)
                    }
                }
                // Over the caption, so the knob and its value stay in view while it turns.
                TooltipContent(offset = 18.0) {{title.clone()}}
            }
            box(class = "syn-knob__value", a11y:hidden = true, on:double_click = move |_| reset()) {
                {readout}
            }
        }
    }
}
