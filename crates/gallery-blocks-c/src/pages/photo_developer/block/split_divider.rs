use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::pointer::{arrow_steps, fraction};

/// The line between before and after. Dragging it captures the pointer, so the drag carries
/// on past the frame's edge; the arrow keys move it in steps of one percent.
#[component]
pub fn SplitDivider(room: Darkroom, frame: NodeRef) -> impl IntoView {
    let node = NodeRef::new();
    let dragging = RwSignal::new_local(false);
    let move_to = move |x: f32| {
        if let Some((t, _)) = fraction(frame, (x, 0.0)) {
            room.split.set(t.clamp(0.02, 0.98));
        }
    };

    view! {
        control(
            node_ref = node,
            class = "pd-split",
            tabindex = Focus::Sequential,
            style:left = move || Some(format!("{:.3}%", room.split.get() * 100.0)),
            attr:data-shown = move || room.compare.get().then(|| "true".to_owned()),
            attr:data-dragging = move || dragging.get().then(|| "true".to_owned()),
            a11y:role = {Role::Slider},
            a11y:label = "Before and after divider",
            a11y:numeric_value = move || (room.split.get() * 100.0).round(),
            on:pointer_down = move |ev| {
                if !ev.primary {
                    return;
                }
                ev.stop_propagation();
                ev.capture_pointer();
                dragging.set(true);
                node.focus();
            },
            on:pointer_move = move |ev| {
                if dragging.get_untracked() {
                    move_to(ev.position.x.0);
                }
            },
            on:pointer_up = move |ev| {
                if dragging.get_untracked() {
                    ev.stop_propagation();
                    ev.release_pointer();
                    dragging.set(false);
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                dragging.set(false);
            },
            on:key_down = move |ev| {
                let Some(steps) = arrow_steps(&ev.key, ev.modifiers) else { return };
                ev.prevent_default();
                ev.stop_propagation();
                room.split.update(|s| *s = (*s + steps * 0.01).clamp(0.02, 0.98));
            }
        ) {
            box(class = "pd-split__line")
            box(class = "pd-split__knob") {
                Lucide(icon = lucide::CHEVRONS_LEFT_RIGHT, size = IconSize::Sm)
            }
        }
    }
}
