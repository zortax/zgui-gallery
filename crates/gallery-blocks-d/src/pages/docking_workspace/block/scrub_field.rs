use zgui::prelude::*;
use zgui::{component, view};

/// A number that is changed by dragging across it, as in Blender and Unity: each pixel moves
/// it one `step`. Focused, the arrow keys move it one step, ten with Shift. The value sits in a
/// slot sized for its widest form, so dragging never changes the row.
#[component]
pub fn ScrubField(
    label: &'static str,
    value: Signal<f64, LocalStorage>,
    #[prop(default = "")] unit: &'static str,
    #[prop(default = 0)] decimals: usize,
    #[prop(default = 1.0)] step: f64,
    #[prop(default = f64::MIN)] min: f64,
    #[prop(default = f64::MAX)] max: f64,
    on_change: UnsyncCallback<f64>,
) -> impl IntoView {
    let start = StoredValue::new_local(None::<(f32, f64)>);
    let set = move |to: f64| on_change.run(to.clamp(min, max));
    let shown = move || format!("{:.*}{unit}", decimals, value.get());

    view! {
        control(
            class = "dockw-scrub",
            tabindex = Focus::Sequential,
            a11y:role = {Role::SpinButton},
            a11y:label = label,
            a11y:numeric_value = move || value.get(),
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    ev.capture_pointer();
                    start.set_value(Some((ev.position.x.0, value.get_untracked())));
                }
            },
            on:pointer_move = move |ev| {
                if let Some((x, from)) = start.get_value() {
                    set(from + f64::from(ev.position.x.0 - x).round() * step);
                }
            },
            on:pointer_up = move |ev| {
                if start.get_value().is_some() {
                    start.set_value(None);
                    ev.release_pointer();
                }
            },
            on:pointer_cancel = move |ev| {
                start.set_value(None);
                ev.release_pointer();
            },
            on:key_down = move |ev| {
                let by = if ev.modifiers.shift() { step * 10.0 } else { step };
                let delta = match &ev.key {
                    Key::Named(NamedKey::ArrowUp | NamedKey::ArrowRight) => by,
                    Key::Named(NamedKey::ArrowDown | NamedKey::ArrowLeft) => -by,
                    _ => return,
                };
                ev.prevent_default();
                ev.stop_propagation();
                set(value.get_untracked() + delta);
            }
        ) {
            text(class = "dockw-scrub__label") {{label}}
            text(class = "dockw-scrub__value") {{shown}}
        }
    }
}
