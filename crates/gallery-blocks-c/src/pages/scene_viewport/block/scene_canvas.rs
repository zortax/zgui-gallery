use zgui::geom::{DevicePx, Point, Rect};
use zgui::prelude::*;

use super::shader::SceneParams;

/// The element the scene is painted in: a custom element that fills its box with the shader.
///
/// It holds the packed parameters it last painted with. Changing them goes through
/// `CustomHandle::update` and `repaint`, so a camera move re-encodes this element alone and
/// leaves every other element's recorded paint to be replayed.
pub struct SceneCanvas {
    pub shader: ShaderHandle<SceneParams>,
    pub params: SceneParams,
}

impl CustomElement for SceneCanvas {
    fn layout(&mut self, cx: &mut CustomLayoutCx<'_>) -> CustomMeasured {
        // The stage's CSS gives it its size; this only answers when asked for an intrinsic one.
        CustomMeasured {
            width: cx.known_width.unwrap_or(640.0 * cx.scale),
            height: cx.known_height.unwrap_or(400.0 * cx.scale),
            ..CustomMeasured::default()
        }
    }

    fn paint(&mut self, painter: &mut ScenePainter<'_>) {
        let whole = Rect::new(Point::new(DevicePx(0.0), DevicePx(0.0)), painter.size());
        self.shader.set_params(self.params);
        painter.effect(whole, 0.0, &self.shader);
    }
}
