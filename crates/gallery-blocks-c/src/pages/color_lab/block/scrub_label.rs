use zgui::prelude::*;
use zgui::{component, view};

use super::channel::Channel;
use super::lab::Lab;

/// How far the pointer travels to sweep a channel's whole range, in CSS pixels.
const SWEEP: f64 = 240.0;

/// The channel's letter, which scrubs: drag it sideways to change the value, with Shift for
/// fine steps. The pointer is captured, so the drag continues past the panel's edge.
#[component]
pub fn ScrubLabel(lab: Lab, channel: Channel) -> impl IntoView {
    // Where the drag started and what the value was then.
    let grab = StoredValue::new_local(None::<(f32, f64)>);
    let scrubbing = RwSignal::new_local(false);

    view! {
        control(
            class = "lab-scrub",
            attr:data-scrubbing = move || scrubbing.get().then(|| "true".to_owned()),
            a11y:hidden = true,
            on:pointer_down = move |ev| {
                if ev.primary {
                    ev.capture_pointer();
                    grab.set_value(Some((ev.position.x.0, lab.channel(channel))));
                    scrubbing.set(true);
                }
            },
            on:pointer_move = move |ev| {
                let Some((x0, start)) = grab.get_value() else { return };
                let fine = if ev.modifiers.shift() { 0.1 } else { 1.0 };
                let moved = f64::from(ev.position.x.0 - x0) * fine;
                lab.set_channel(channel, start + moved / SWEEP * channel.max());
            },
            on:pointer_up = move |ev| {
                if grab.get_value().is_some() {
                    ev.release_pointer();
                    grab.set_value(None);
                    scrubbing.set(false);
                    lab.commit();
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                grab.set_value(None);
                scrubbing.set(false);
            }
        ) {
            {channel.letter()}
        }
    }
}
