use zgui::prelude::*;
use zgui::{component, view};

use super::data::{SCENE_H, SCENE_W, caption};
use super::geometry::{pct, px};
use super::scene_paint::{paint, pick};
use super::selection_box::SelectionBoxProps;
use super::workspace::Workspace;

/// The scene at 16:9, as large as its panel allows. The canvas draws the picture and the words
/// are elements over it, placed in shares of the stage, so they scale with it. While `editing`,
/// a press selects the node under it and the selection is outlined.
#[component]
pub fn Stage(ws: Workspace, editing: bool) -> impl IntoView {
    let studio = ws.studio;
    let host = NodeRef::new();
    let stage = NodeRef::new();
    let size = host.observe_border_size();
    let pad = if editing { 28.0 } else { 14.0 };
    // The largest 16:9 box that fits the panel, centred in it.
    let fit = move || {
        let measured = size.get()?;
        let scale = host.scale().max(0.1);
        let (w, h) = (
            measured.width.0 / scale - 2.0 * pad,
            measured.height.0 / scale - 2.0 * pad,
        );
        let ratio = (SCENE_W / SCENE_H) as f32;
        let (fw, fh) = if w / h > ratio {
            (h * ratio, h)
        } else {
            (w, w / ratio)
        };
        Some((
            pad + (w - fw) / 2.0,
            pad + (h - fh) / 2.0,
            fw.max(0.0),
            fh.max(0.0),
        ))
    };
    let side = move |pick: fn((f32, f32, f32, f32)) -> f32| fit().map(|f| px(pick(f)));

    let art = zgui::elements::canvas()
        .class("dockw-stage__art")
        .draw(move |cx| {
            let scale = f64::from(cx.size.width.0) / SCENE_W;
            let phase = studio.playhead.get() * 1.6;
            studio
                .nodes
                .with(|nodes| paint(cx.scene, nodes, scale, phase));
        });
    let words = [8, 10, 11, 12]
        .into_iter()
        .map(|id| view! { Caption(ws = ws, id = id) }.into_view())
        .collect::<Vec<_>>();
    let select = move |ev: &mut EventCx<'_, events::PointerDown>| {
        if !editing || ev.button != Some(PointerButton::Primary) {
            return;
        }
        let Some(b) = stage.window_bounds() else {
            return;
        };
        let scale = stage.scale().max(0.1);
        let (x, y) = (
            ev.position.x.0 - b.origin.x.0 / scale,
            ev.position.y.0 - b.origin.y.0 / scale,
        );
        let units = SCENE_W / f64::from((b.size.width.0 / scale).max(1.0));
        if let Some(id) = studio
            .nodes
            .with_untracked(|n| pick(n, f64::from(x) * units, f64::from(y) * units))
        {
            studio.selected.set(id);
        }
    };

    view! {
        box(node_ref = host, class = "dockw-stage-host", attr:data-editing = editing.then(|| "true".to_owned())) {
            box(
                node_ref = stage,
                class = "dockw-stage",
                style:left = move || side(|f| f.0),
                style:top = move || side(|f| f.1),
                style:width = move || side(|f| f.2),
                style:height = move || side(|f| f.3),
                var:--dockw-unit = move || fit().map(|f| px(f.2 / 100.0)),
                attr:data-paused = move || (!studio.running.get() && !editing).then(|| "true".to_owned()),
                on:pointer_down = select
            ) {
                {art.into_view()}
                {words}
                {editing.then(|| view! { SelectionBox(ws = ws) }.into_view())}
            }
        }
    }
}

/// The words of the logo or of a button, over the canvas.
#[component]
fn Caption(ws: Workspace, id: u32) -> impl IntoView {
    let studio = ws.studio;
    let node = move || studio.node(id);
    let at =
        move |pick: fn(&super::data::SceneNode) -> f64, of: f64| node().map(|n| pct(pick(&n) / of));
    let text = caption(id).unwrap_or_default();

    view! {
        box(
            class = "dockw-caption",
            attr:data-node = id.to_string(),
            style:left = move || at(|n| n.x, SCENE_W),
            style:top = move || at(|n| n.y, SCENE_H),
            style:width = move || at(|n| n.w, SCENE_W),
            style:height = move || at(|n| n.h, SCENE_H),
            style:opacity = move || node().map(|n| if n.visible { format!("{:.2}", n.opacity) } else { "0".to_owned() }),
            style:transform = move || node().map(|n| format!("rotate({:.1}deg)", n.rotation)),
            a11y:hidden = true
        ) {
            text(class = "dockw-caption__text") {{text}}
        }
    }
}
