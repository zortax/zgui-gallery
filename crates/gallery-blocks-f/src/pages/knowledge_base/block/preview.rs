use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::kb::Kb;
use super::markdown::Placed;
use super::preview_block::PreviewBlockProps;
use super::properties::PropertiesProps;

/// The open note, rendered: its title, its properties and its blocks.
///
/// Each block is keyed by its text, so typing re-renders only the block being typed in; the
/// others keep their elements. The preview scrolls inside its column, which keeps its
/// scrollbar's gutter at all times, so a note growing past the column's height never narrows it.
#[component]
pub fn Preview(kb: Kb) -> impl IntoView {
    let title = move || kb.active.get().map(|id| kb.title(id)).unwrap_or_default();
    let blocks = move || kb.parsed.with(|note| note.blocks.clone());
    let empty = move || kb.parsed.with(|note| note.blocks.is_empty());
    // Another note starts at its top.
    let port = kb.preview;
    let to_top = RenderEffect::new(move |_| {
        kb.active.get();
        port.scroll_to(
            ScrollTarget::Offset(Point::new(DevicePx(0.0), DevicePx(0.0))),
            ScrollBehavior::Instant,
        );
    });
    on_cleanup_local(move || drop(to_top));

    view! {
        scroll(
            node_ref = port,
            class = "kb-preview",
            a11y:role = {Role::Document},
            a11y:label = "Preview"
        ) {
            column(class = "kb-preview__page") {
                text(class = "kb-preview__title") {{title}}
                Properties(kb = kb)
                for placed in move || blocks(), key = |placed: &Placed| placed.key {
                    PreviewBlock(kb = kb, placed = placed)
                }
                row(class = "kb-preview__empty", attr:data-shown = move || empty().then(|| "true".to_owned())) {
                    Lucide(icon = lucide::SQUARE_PEN, size = IconSize::Sm)
                    text {"Nothing here yet. Start writing in the editor."}
                }
            }
        }
    }
}
