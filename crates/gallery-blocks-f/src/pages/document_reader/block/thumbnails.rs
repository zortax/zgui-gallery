use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::model::PAGE_W;
use super::page_sheet::PageSheetProps;
use super::reader::{Reader, flag};

/// How wide a thumbnail's paper is, and how tall one row of the rail is, in CSS pixels. Every
/// row is the same height, so where a page's row is needs no measuring.
const THUMB_W: f32 = 128.0;
const ROW: f32 = 210.0;
const TOP: f32 = 12.0;

/// The rail of miniature pages. Each is the page's own sheet, scaled down; the page being read
/// is ringed, a press goes to a page, and the rail follows the reading so that page stays in
/// sight.
///
/// The rail is one stop for Tab: Up and Down, Page Up and Page Down, Home and End move through
/// the document, and the page being read is the rail's active descendant.
#[component]
pub fn Thumbnails(reader: Reader) -> impl IntoView {
    let rail = reader.thumbs;
    let pages = reader.page_count();
    // Keeps the page being read inside the rail's view, scrolling it as little as it takes.
    let follow = RenderEffect::new(move |_| {
        let page = reader.page.get();
        let at = rail.scroll_position();
        let px = rail.scale();
        let (top, height) = (at.offset.y.0 / px, at.scrollport.height.0 / px);
        let row = TOP + page as f32 * ROW;
        let to = if row < top {
            row - TOP
        } else if row + ROW > top + height {
            row + ROW - height + TOP
        } else {
            return;
        };
        let to = Point::new(DevicePx(0.0), DevicePx(to.max(0.0) * px));
        rail.scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Smooth);
    });
    on_cleanup_local(move || drop(follow));

    view! {
        scroll(
            node_ref = rail,
            class = "reader-thumbs",
            tabindex = Focus::Sequential,
            a11y:role = {Role::ListBox},
            a11y:label = "Pages",
            a11y:active_descendant = move || reader.thumb_item.id(),
            var:--reader-thumb-w = {Some(format!("{THUMB_W}px"))},
            var:--reader-thumb-row = {Some(format!("{ROW}px"))},
            on:key_down = move |ev| {
                let page = reader.page.get_untracked();
                let to = match &ev.key {
                    Key::Named(NamedKey::ArrowUp | NamedKey::PageUp) => page.saturating_sub(1),
                    Key::Named(NamedKey::ArrowDown | NamedKey::PageDown) => page + 1,
                    Key::Named(NamedKey::Home) => 0,
                    Key::Named(NamedKey::End) => pages - 1,
                    _ => return,
                };
                reader.go_to_page(to);
                ev.prevent_default();
                ev.stop_propagation();
            }
        ) {
            column(class = "reader-thumbs__list") {
                {{(0..pages).map(|page| view! { Thumbnail(reader = reader, page = page) }.into_view()).collect::<Vec<_>>()}}
            }
        }
    }
}

#[component]
fn Thumbnail(reader: Reader, page: usize) -> impl IntoView {
    let node = NodeRef::new();
    let current = move || reader.page.get() == page;
    reader.thumb_item.track(node, current);
    let scale = THUMB_W / PAGE_W;
    view! {
        control(
            class = "reader-thumb",
            node_ref = node,
            // The rail is the tab stop; its rows are reached with the arrow keys.
            tabindex = Focus::Programmatic,
            a11y:role = {Role::ListBoxOption},
            a11y:label = {format!("Page {}", page + 1)},
            a11y:selected = current,
            attr:data-current = move || flag(current()),
            on:click = move |_| reader.go_to_page(page)
        ) {
            box(class = "reader-thumb__paper") {
                box(class = "reader-thumb__sheet", style:transform = {Some(format!("scale({scale})"))}) {
                    PageSheet(reader = reader, page = page, live = false)
                }
            }
            box(class = "reader-thumb__number") {{(page + 1).to_string()}}
        }
    }
}
