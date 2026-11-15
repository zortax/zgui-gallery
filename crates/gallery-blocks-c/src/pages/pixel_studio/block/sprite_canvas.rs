use zgui::component;
use zgui::prelude::*;

use super::render::{self, Scene};
use super::sprite::SIZE;
use super::studio::Studio;

/// The frame being edited, drawn by a `canvas` whose view box is the sprite, so its shapes are
/// written in sprite pixels and a zoom only scales them. The picture is built in a memo from
/// the sprite, the frame, the shape being dragged out and the onion skin; the memo hands each
/// build the one before, so a stroke rebuilds only the painted layer's shapes, and the canvas
/// draws whatever the memo holds. The canvas is built once and never rebuilt.
#[component]
pub fn SpriteCanvas(studio: Studio) -> impl IntoView {
    let backdrop = render::checkerboard();
    let scene = Memo::new(move |before: Option<&Scene>| {
        let frame = studio.frame.get();
        let active = studio.layer.get();
        let pending = studio.pending.get();
        let onion = studio.onion.get();
        studio.sprite.with(|sprite| {
            let shape = pending.as_ref().map(|p| (active, p));
            Scene::build(sprite, frame, shape, onion, before)
        })
    });
    let side = SIZE as f32;
    zgui::elements::canvas()
        .class("ps-pixels")
        .view_box(0.0, 0.0, side, side)
        .draw(move |cx| scene.with(|scene| render::draw(cx.scene, &backdrop, scene)))
        .into_view()
}
