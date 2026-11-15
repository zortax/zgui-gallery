use zgui::prelude::*;
use zgui::{component, view};

use super::collected_layer::CollectedLayerProps;
use super::dragging::local;
use super::edge_layer::EdgeLayerProps;
use super::folder_layer::FolderLayerProps;
use super::hover_ring::HoverRingProps;
use super::kind::Kind;
use super::kind_layer::KindLayerProps;
use super::labels::LabelsProps;
use super::sun_view::SunViewProps;
use super::usage::{Usage, View};

/// The map: the treemap, or the sunburst, cross-fading in one place. Canvases draw the cells
/// and elements over them carry the names and the hover ring; a canvas has no hit testing, so
/// the stage finds the cell or segment under the pointer itself, from what is being drawn.
///
/// A press that moves becomes a drag towards the collector (the block follows it from there);
/// a press that does not is a click, which opens the folder under it. The mouse's back button
/// goes back.
#[component]
pub fn Stage(usage: Usage) -> impl IntoView {
    let hit = move |x: f32, y: f32| {
        let (x, y) = local(usage.stage, x, y)?;
        let (x, y) = (f64::from(x), f64::from(y));
        match usage.view.get_untracked() {
            View::Treemap => usage.frame.with_untracked(|f| f.hit(x, y)),
            View::Sunburst => {
                let rings = usage.rings_untracked();
                usage.segments.with_untracked(|s| rings.hit(s, x, y))
            }
        }
    };
    // In the sunburst, the hole in the middle stands for the folder shown and goes up.
    let in_hole = move |x: f32, y: f32| {
        usage.view.get_untracked() == View::Sunburst
            && local(usage.stage, x, y)
                .is_some_and(|(x, y)| usage.rings_untracked().in_hole(f64::from(x), f64::from(y)))
    };
    let shown = move |view: View| (usage.view.get() == view).then(|| "true".to_owned());
    // Bottom to top: the folders' frames, the files of each kind, the folders' edges and the
    // collector's marks. Every layer is built once and redraws itself.
    let mut layers = vec![AnyView::new(view! { FolderLayer(usage = usage) })];
    layers.extend(
        Kind::ALL
            .iter()
            .map(|&kind| AnyView::new(view! { KindLayer(usage = usage, kind = kind) })),
    );
    layers.push(AnyView::new(view! { EdgeLayer(usage = usage) }));
    layers.push(AnyView::new(view! { CollectedLayer(usage = usage) }));
    let label = move || {
        let tree = usage.tree();
        format!("Treemap of {}", tree.path(usage.folder.get()))
    };

    view! {
        box(
            class = "dusage-stage",
            node_ref = usage.stage,
            a11y:role = {Role::Image},
            a11y:label = label,
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Back) {
                    usage.back();
                    return;
                }
                if ev.button != Some(PointerButton::Primary) {
                    return;
                }
                let (x, y) = (ev.position.x.0, ev.position.y.0);
                if let Some(id) = hit(x, y) {
                    usage.press(id, x, y);
                }
            },
            on:pointer_move = move |ev| {
                if usage.dragging_untracked() {
                    return;
                }
                let under = hit(ev.position.x.0, ev.position.y.0);
                if usage.hovered.get_untracked() != under {
                    usage.hovered.set(under);
                }
            },
            on:pointer_leave = move |_| usage.hovered.set(None),
            on:click = move |ev| {
                if in_hole(ev.position.x.0, ev.position.y.0) {
                    usage.up();
                    return;
                }
                let target = hit(ev.position.x.0, ev.position.y.0).and_then(|id| usage.opens(id));
                if let Some(target) = target {
                    usage.open(target);
                }
            }
        ) {
            // The two views share the stage and cross-fade.
            box(class = "dusage-view", attr:data-shown = move || shown(View::Treemap)) {
                box(
                    class = "dusage-zoom",
                    attr:data-zoom = move || usage.zoom.with(|z| z.as_ref().map(|_| "from".to_owned())),
                    style:transform = move || usage.zoom.with(|z| z.as_ref().map(|z| z.from.clone()))
                ) {
                    {layers}
                    Labels(usage = usage)
                    HoverRing(usage = usage)
                }
            }
            box(class = "dusage-view", attr:data-shown = move || shown(View::Sunburst)) {
                SunView(usage = usage)
            }
        }
    }
}
