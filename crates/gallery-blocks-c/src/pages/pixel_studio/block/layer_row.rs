use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::cel_cell::CelCellProps;
use super::layer_rename::LayerRenameProps;
use super::layer_toggle::LayerToggleProps;
use super::pointer::flag;
use super::scrub_field::ScrubFieldProps;
use super::studio::Studio;

/// Every row is this tall, so a row's place is its index times this.
pub const ROW: f64 = 30.0;
/// Every frame's column is this wide.
pub const CELL: f64 = 30.0;

/// One layer across the timeline: visibility and lock, the name (double-click or F2 renames
/// it in place), the opacity as a field that scrubs, and one cell per frame. Clicking the row
/// makes the layer the one strokes go to.
#[component]
pub fn LayerRow(studio: Studio, id: u32, order: Memo<Vec<u32>>) -> impl IntoView {
    let info = Memo::new(move |_| {
        studio
            .layers
            .with(|l| l.iter().find(|l| l.id == id).cloned())
    });
    let place = move || order.with(|o| o.iter().position(|&o| o == id).unwrap_or(0));
    let name = move || info.with(|i| i.as_ref().map(|i| i.name.clone()).unwrap_or_default());
    let visible = move || info.with(|i| i.as_ref().is_some_and(|i| i.visible));
    let locked = move || info.with(|i| i.as_ref().is_some_and(|i| i.locked));
    let active = move || studio.layer.get() == id;
    let renaming = move || studio.renaming.get() == Some(id);

    view! {
        control(
            class = "ps-layer",
            tabindex = Focus::Programmatic,
            attr:data-active = move || flag(active()),
            attr:data-hidden = move || flag(!visible()),
            attr:data-locked = move || flag(locked()),
            style:transform = move || Some(format!("translateY({}px)", place() as f64 * ROW)),
            a11y:role = {Role::ListItem},
            a11y:label = move || name(),
            a11y:selected = move || active(),
            on:click = move |_| studio.select_layer(id),
            on:double_click = move |_| studio.renaming.set(Some(id))
        ) {
            row(class = "ps-layer__head") {
                LayerToggle(
                    on = Signal::derive_local(visible),
                    on_icon = lucide::EYE,
                    off_icon = lucide::EYE_OFF,
                    on_label = "Hide",
                    off_label = "Show",
                    class = "ps-layer__eye",
                    on:click:stop = move |_| studio.toggle_visible(id)
                )
                LayerToggle(
                    on = Signal::derive_local(move || !locked()),
                    on_icon = lucide::LOCK_OPEN,
                    off_icon = lucide::LOCK,
                    on_label = "Lock",
                    off_label = "Unlock",
                    class = "ps-layer__lock",
                    on:click:stop = move |_| studio.toggle_locked(id)
                )
                stack(class = "ps-layer__name-slot") {
                    text(class = "ps-layer__name") {{move || name()}}
                    // The field is laid over the name rather than replacing it, so the row
                    // keeps its layout while it is renamed.
                    if move || renaming() {
                        LayerRename(studio = studio, id = id, name = name())
                    } else {}
                }
                ScrubField(
                    value = Signal::derive_local(move || studio.opacity(id)),
                    set = UnsyncCallback::new(move |v| studio.set_opacity(id, v)),
                    done = UnsyncCallback::new(move |()| studio.commit()),
                    name = "Opacity",
                    icon = lucide::BLEND,
                    unit = "%",
                    min = 0.0,
                    max = 100.0,
                    px_per_step = 1.5,
                    class = "ps-layer__opacity"
                )
            }
            box(class = "ps-layer__cels") {
                for frame in move || studio.frames.get(), key = |f: &u32| *f {
                    CelCell(studio = studio, layer = id, frame = frame)
                }
            }
        }
    }
}
