use zgui::geom::{Device, DevicePx, Size};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

/// The `####` of a number too wide for its column: as many marks as fit the cell's `room`,
/// laid over the number, which keeps its place underneath so it can be measured again.
#[component]
pub fn Hashes(room: Signal<Size<DevicePx, Device>, LocalStorage>) -> impl IntoView {
    let marks = NodeRef::new();
    let count = RwSignal::new_local(1_usize);
    let width = marks.observe_border_size();
    // Each mark is as wide as the others, so one measurement says how many fit; the second
    // pass finds the same count and stops.
    let fit = RenderEffect::new(move |_| {
        let Some(width) = width.get() else { return };
        let each = width.width.0 / count.get_untracked() as f32;
        if each > 0.0 {
            let fits = ((room.get().width.0 / each).floor() as usize).max(1);
            if fits != count.get_untracked() {
                count.set(fits);
            }
        }
    });
    on_cleanup_local(move || drop(fit));

    view! {
        box(class = "sheet-cell__hashes", a11y:hidden = true) {
            text(node_ref = marks) {{move || "#".repeat(count.get())}}
        }
    }
}
