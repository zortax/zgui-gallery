use zgui::prelude::*;
use zgui::{component, view};

use super::geometry::{GAP, PAD};
use super::page_slot::PageSlotProps;
use super::reader::Reader;

/// The pages, one under another in a scroll region.
///
/// The region always keeps its vertical scrollbar's gutter, so the width the pages are fitted
/// to never changes as they are zoomed. Ctrl and the wheel zoom about the pointer instead of
/// scrolling; every other press on the pages belongs to the current tool, and the column of
/// pages captures the pointer for it, so a drag goes on outside the page it began on.
#[component]
pub fn Viewer(reader: Reader) -> impl IntoView {
    let pages = reader.page_count();
    let tool = move || Some(reader.tool.get().key().to_owned());

    view! {
        scroll(
            node_ref = reader.port,
            class = "reader-port",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Document},
            a11y:label = "Document",
            attr:data-tool = tool,
            var:--reader-pad = {Some(format!("{PAD}px"))},
            var:--reader-gap = {Some(format!("{GAP}px"))},
            on:scroll = move |ev| reader.scrolled(ev.offset.x.0, ev.offset.y.0),
            on:wheel = move |ev| {
                if ev.modifiers.primary() {
                    let dy = ev.delta.to_pixels(zgui::geom::CssPx(40.0)).height.0;
                    reader.zoom_wheel(dy, (ev.position.x.0, ev.position.y.0));
                    ev.prevent_default();
                }
            }
        ) {
            column(
                class = "reader-pages",
                on:pointer_down = move |ev| {
                    if ev.button == Some(PointerButton::Primary) {
                        reader.port.focus();
                        reader.press(ev.position.x.0, ev.position.y.0);
                        if reader.is_pressed() {
                            ev.capture_pointer();
                        }
                        ev.prevent_default();
                    }
                },
                on:pointer_move = move |ev| {
                    if reader.is_pressed() {
                        reader.drag(ev.position.x.0, ev.position.y.0);
                    }
                },
                on:pointer_up = move |ev| {
                    if reader.is_pressed() {
                        ev.release_pointer();
                        reader.release(ev.position.x.0, ev.position.y.0);
                    }
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    reader.release(ev.position.x.0, ev.position.y.0);
                }
            ) {
                {{(0..pages).map(|page| view! { PageSlot(reader = reader, page = page) }.into_view()).collect::<Vec<_>>()}}
            }
        }
    }
}
