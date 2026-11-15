use gallery_kit::icons::lucide;
use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::data::PAGE;
use super::layer_row::{LayerRowProps, ROW};
use super::studio::Studio;
use super::tool_button::ToolButtonProps;
use super::tree;

/// The layers of the page as a tree, top of the stack first. Rows have one fixed height and
/// are placed by `transform` from their index, so folding a group or reordering layers slides
/// the rows rather than relaying them out. The list keeps its scrollbar gutter, so the rows
/// keep their width as it grows and shrinks.
#[component]
pub fn LayersPanel(studio: Studio) -> impl IntoView {
    let rows = Memo::new(move |_| {
        let folded = studio.collapsed.get();
        studio.shapes.with(|s| tree::layer_rows(s, &folded))
    });
    let ids = Memo::new(move |_| rows.with(|r| r.iter().map(|r| r.0).collect::<Vec<u32>>()));
    let count = move || studio.shapes.with(Vec::len);

    // A layer picked on the canvas is shown in the tree: the containers around it unfold, and
    // the list scrolls to it when it is out of sight.
    let scroll = NodeRef::new();
    let reveal = RenderEffect::new(move |_| {
        let picked = studio.selection.get();
        let around: Vec<u32> = studio.shapes.with_untracked(|s| {
            picked
                .iter()
                .flat_map(|&id| tree::ancestors(s, id))
                .collect()
        });
        if studio
            .collapsed
            .with_untracked(|c| around.iter().any(|a| c.contains(a)))
        {
            studio
                .collapsed
                .update(|c| c.retain(|f| !around.contains(f)));
        }
        let Some(&first) = picked.first() else { return };
        let folded = studio.collapsed.get_untracked();
        let index = studio.shapes.with_untracked(|s| {
            tree::layer_rows(s, &folded)
                .iter()
                .position(|r| r.0 == first)
        });
        if let Some(index) = index {
            bring_into_view(scroll, index);
        }
    });
    on_cleanup_local(move || drop(reveal));

    let fold_all = move || {
        let containers: Vec<u32> = studio.shapes.with_untracked(|s| {
            s.iter()
                .filter(|s| s.kind.is_container() && s.parent.is_some())
                .map(|s| s.id)
                .collect()
        });
        studio.collapsed.set(containers);
    };

    view! {
        column(class = "vc-layers") {
            row(class = "vc-pane-head") {
                column(class = "vc-pane-head__text") {
                    text(class = "vc-pane-head__title") {"Layers"}
                    text(class = "vc-pane-head__meta") {{move || format!("{PAGE} · {} layers", count())}}
                }
                ToolButton(
                    icon = lucide::LIST_COLLAPSE,
                    label = "Fold every group",
                    class = "vc-layers__fold",
                    on:click = move |_| fold_all()
                )
            }
            box(node_ref = scroll, class = "vc-layers__scroll") {
                box(
                    class = "vc-layers__rows",
                    a11y:role = {Role::Tree},
                    a11y:label = "Layers",
                    style:height = move || Some(format!("{}px", rows.with(Vec::len) as f64 * ROW))
                ) {
                    for id in move || ids.get(), key = |id: &u32| *id {
                        LayerRow(studio = studio, id = id, rows = rows)
                    }
                }
            }
        }
    }
}

/// Scrolls the list so row `index` shows, a third of the way down, if it is out of sight.
fn bring_into_view(scroll: NodeRef, index: usize) {
    let at = scroll.scroll_position();
    let scale = scroll.scale();
    let top = index as f32 * ROW as f32 * scale;
    let (seen, room) = (at.offset.y.0, at.scrollport.height.0);
    if top >= seen && top + ROW as f32 * scale <= seen + room {
        return;
    }
    let to = Point::new(DevicePx(0.0), DevicePx((top - room / 3.0).max(0.0)));
    scroll.scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Smooth);
}
