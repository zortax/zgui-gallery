use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::param::Param;

/// How far the pointer travels to sweep a setting's whole range, in CSS pixels.
const SWEEP: f64 = 320.0;

/// The setting's name, which scrubs: drag it sideways to change the value, with Shift for
/// fine steps. The pointer is captured, so the drag continues past the panel's edge, and the
/// change is recorded once, on release.
#[component]
pub fn ScrubLabel(room: Darkroom, param: Param) -> impl IntoView {
    // Where the drag started and what the value was then.
    let grab = StoredValue::new_local(None::<(f32, f64)>);
    let scrubbing = RwSignal::new_local(false);
    let (min, max) = param.range();

    view! {
        control(
            class = "pd-scrub",
            attr:data-scrubbing = move || scrubbing.get().then(|| "true".to_owned()),
            a11y:hidden = true,
            on:pointer_down = move |ev| {
                if ev.primary {
                    ev.capture_pointer();
                    grab.set_value(Some((ev.position.x.0, room.value(param))));
                    scrubbing.set(true);
                }
            },
            on:pointer_move = move |ev| {
                let Some((x0, start)) = grab.get_value() else { return };
                let fine = if ev.modifiers.shift() { 0.1 } else { 1.0 };
                let moved = f64::from(ev.position.x.0 - x0) * fine;
                room.set(param, start + moved / SWEEP * (max - min));
            },
            on:pointer_up = move |ev| {
                if grab.get_value().is_some() {
                    ev.release_pointer();
                    grab.set_value(None);
                    scrubbing.set(false);
                    room.commit();
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                grab.set_value(None);
                scrubbing.set(false);
            },
            on:double_click = move |_| room.reset(param)
        ) {
            {param.name()}
        }
    }
}
