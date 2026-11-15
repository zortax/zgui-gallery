use gallery_kit::icons::lucide;
use zgui::geom::{Device, DevicePx, Point};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::data::PALETTE;
use super::lab::Lab;
use super::recent_strip::RecentStripProps;
use super::swatch_row::{ROW, SwatchRowProps};
use super::tool_button::ToolButtonProps;

/// The swatch library and, under it, the colours picked recently.
#[component]
pub fn LibraryPane(lab: Lab) -> impl IntoView {
    let ids = move || {
        lab.library
            .with(|library| library.iter().map(|s| s.id).collect::<Vec<_>>())
    };
    let count = move || lab.library.with(Vec::len);
    let list = NodeRef::new();
    // A swatch being renamed is scrolled into view. Rows are placed by transforms, which an
    // into-view scroll does not measure, so the list is scrolled to the row's offset instead.
    let reveal = RenderEffect::new(move |_| {
        let Some(id) = lab.renaming.get() else { return };
        let at = list.scroll_position();
        let scale = f64::from(list.scale());
        let top = lab.index_of(id) as f64 * ROW * scale;
        let (from, port) = (f64::from(at.offset.y.0), f64::from(at.scrollport.height.0));
        let to = if top < from {
            top
        } else if top + ROW * scale > from + port {
            top + ROW * scale - port
        } else {
            return;
        };
        let offset = Point::<DevicePx, Device>::new(DevicePx(0.0), DevicePx(to as f32));
        list.scroll_to(ScrollTarget::Offset(offset), ScrollBehavior::Smooth);
    });
    on_cleanup_local(move || drop(reveal));

    view! {
        column(
            class = "lab-library",
            attr:data-format = move || Some(lab.format.get().key().to_owned())
        ) {
            row(class = "lab-pane-head") {
                column(class = "lab-pane-head__text") {
                    text(class = "lab-pane-head__title") {"Library"}
                    text(class = "lab-pane-head__meta") {
                        {move || format!("{PALETTE} · {:02} swatches", count())}
                    }
                }
                ToolButton(
                    icon = lucide::PLUS,
                    label = "Add the current colour",
                    on:click = move |_| {
                        lab.add_current();
                    }
                )
            }
            // The list keeps its scrollbar gutter whether or not it overflows, so adding or
            // deleting a swatch never changes how wide the rows are.
            box(
                node_ref = list,
                class = "lab-library__scroll",
                a11y:role = {Role::List}, a11y:label = "Swatches"
            ) {
                box(
                    class = "lab-library__rows",
                    style:height = move || Some(format!("{}px", count() as f64 * ROW))
                ) {
                    for id in move || ids(), key = |id: &u32| *id {
                        SwatchRow(lab = lab, id = id)
                    }
                }
            }
            RecentStrip(lab = lab)
        }
    }
}
