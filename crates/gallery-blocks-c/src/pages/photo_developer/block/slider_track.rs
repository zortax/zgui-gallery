use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::param::{Param, Track};
use super::pointer::{arrow_steps, fraction};

/// A slider for one setting. A press on the rail jumps there; a press on the thumb picks it up
/// where it is, so a double-click on the thumb resets without moving it first. Either way the
/// pointer is captured and the change is recorded once, on release.
#[component]
pub fn SliderTrack(room: Darkroom, param: Param) -> impl IntoView {
    let node = NodeRef::new();
    // The rail is inset from the control's edges so the thumb never covers the label; positions
    // are measured against the rail.
    let rail = NodeRef::new();
    // How far from the pointer the thumb's centre was when it was picked up.
    let grip = StoredValue::new_local(None::<f64>);
    let dragging = RwSignal::new_local(false);
    let (min, max) = param.range();
    let at = move |value: f64| (value - min) / (max - min);
    let position = move || at(room.value(param));
    let set_from = move |x: f32, offset: f64| {
        if let Some((t, _)) = fraction(rail, (x, 0.0)) {
            room.set(param, min + (t + offset).clamp(0.0, 1.0) * (max - min));
        }
    };
    // The fill runs from the middle on settings that go either way, from the start otherwise.
    let fill = move || {
        let (from, to) = match param.track() {
            Track::Centered => {
                let (a, b) = (at(room.default_value(param)), position());
                (a.min(b), a.max(b))
            }
            Track::FromStart => (0.0, position()),
            Track::Gradient(_) => (0.0, 0.0),
        };
        Some(format!(
            "left: {:.3}%; width: {:.3}%",
            from * 100.0,
            (to - from) * 100.0
        ))
    };
    let gradient = match param.track() {
        Track::Gradient(key) => key,
        _ => "none",
    };

    view! {
        control(
            node_ref = node,
            class = "pd-track",
            tabindex = Focus::Sequential,
            attr:data-gradient = gradient,
            attr:data-dragging = move || dragging.get().then(|| "true".to_owned()),
            a11y:role = {Role::Slider},
            a11y:label = param.name(),
            a11y:numeric_value = move || room.value(param),
            on:pointer_down = move |ev| {
                if !ev.primary {
                    return;
                }
                let Some((t, _)) = fraction(rail, (ev.position.x.0, 0.0)) else { return };
                let width = rail.window_bounds().map_or(1.0, |b| f64::from(b.size.width.0));
                let near = (t - position()).abs() * width / f64::from(rail.scale()) < 9.0;
                let offset = if near { position() - t } else { 0.0 };
                ev.capture_pointer();
                grip.set_value(Some(offset));
                dragging.set(true);
                node.focus();
                set_from(ev.position.x.0, offset);
            },
            on:pointer_move = move |ev| {
                if let Some(offset) = grip.get_value() {
                    set_from(ev.position.x.0, offset);
                }
            },
            on:pointer_up = move |ev| {
                if grip.get_value().is_some() {
                    ev.release_pointer();
                    grip.set_value(None);
                    dragging.set(false);
                    room.commit();
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                grip.set_value(None);
                dragging.set(false);
            },
            on:double_click = move |_| room.reset(param),
            on:key_down = move |ev| {
                let to = match &ev.key {
                    Key::Named(NamedKey::Home) => min,
                    Key::Named(NamedKey::End) => max,
                    Key::Named(NamedKey::Delete | NamedKey::Backspace) => room.default_value(param),
                    key => {
                        let Some(steps) = arrow_steps(key, ev.modifiers) else { return };
                        room.value(param) + steps * param.step()
                    }
                };
                ev.prevent_default();
                ev.stop_propagation();
                room.set(param, to);
                room.commit();
            }
        ) {
            box(node_ref = rail, class = "pd-track__rail") {
                box(class = "pd-track__fill", style = fill)
                box(class = "pd-track__zero", style:left = move || {
                    Some(format!("{:.3}%", at(room.default_value(param)) * 100.0))
                })
                box(class = "pd-track__thumb", style:left = move || Some(format!("{:.3}%", position() * 100.0)))
            }
        }
    }
}
