//! Drawing the title screen: a sunset over the harbour, the lighthouse, the gulls and the menu's
//! button plates. The words are elements laid over the canvas, which draws no text.

use std::f64::consts::PI;

use zgui::canvas::zgui_color::Color;
use zgui::canvas::{Brush, CanvasScene, ShapeBuilder};
use zgui::elements::kurbo::{Affine, BezPath, Circle, Point, Rect, RoundedRect, Shape as _};

use super::data::{NodeKind, SceneNode};

/// Paints `nodes` in their order, in the scene's own units scaled by `scale`. `phase` moves the
/// waves.
pub fn paint(scene: &mut CanvasScene, nodes: &[SceneNode], scale: f64, phase: f64) {
    scene.set_transform(Affine::scale(scale));
    for node in nodes.iter().filter(|n| n.visible) {
        let place = place(node);
        let a = node.opacity as f32;
        match (node.kind, node.name) {
            (NodeKind::Gradient, _) => sky(scene, node, a),
            (NodeKind::Sprite, "Sun") => sun(scene, node, a),
            (NodeKind::Waves, _) => sea(scene, node, a, phase),
            (NodeKind::Sprite, _) => lighthouse(scene, node, place, a),
            (NodeKind::Particles, _) => gulls(scene, node, place, a),
            (NodeKind::Button, _) => plate(scene, node, place, a),
            _ => {}
        }
    }
}

fn rgba(hex: u32, alpha: f32) -> Color {
    let channel = |shift: u32| ((hex >> shift) & 0xff) as f32 / 255.0;
    Color::srgb(channel(16), channel(8), channel(0), alpha)
}

/// The node's rotation about its own middle.
fn place(node: &SceneNode) -> Affine {
    let middle = Point::new(node.x + node.w / 2.0, node.y + node.h / 2.0);
    Affine::rotate_about(node.rotation * PI / 180.0, middle)
}

fn rect(node: &SceneNode) -> Rect {
    Rect::new(node.x, node.y, node.x + node.w, node.y + node.h)
}

fn fill(scene: &mut CanvasScene, path: BezPath, brush: Brush) {
    scene.push(ShapeBuilder::new(path).fill(brush).build());
}

fn linear(top: f64, bottom: f64, stops: Vec<(f32, Color)>) -> Brush {
    Brush::Linear {
        start: Point::new(0.0, top),
        end: Point::new(0.0, bottom),
        stops,
        repeating: false,
    }
}

fn sky(scene: &mut CanvasScene, node: &SceneNode, a: f32) {
    let brush = linear(
        node.y,
        node.y + node.h,
        vec![
            (0.0, rgba(0x1d2b53, a)),
            (0.55, rgba(0x7e4a8a, a)),
            (0.85, rgba(0xe9846b, a)),
            (1.0, rgba(0xf6c177, a)),
        ],
    );
    fill(scene, rect(node).to_path(0.1), brush);
}

fn sun(scene: &mut CanvasScene, node: &SceneNode, a: f32) {
    let middle = Point::new(node.x + node.w / 2.0, node.y + node.h / 2.0);
    let r = node.w.min(node.h) / 2.0;
    let glow = Brush::Radial {
        center: middle,
        radius_x: r * 1.8,
        radius_y: r * 1.8,
        stops: vec![(0.0, rgba(0xffd88a, 0.55 * a)), (1.0, rgba(0xffd88a, 0.0))],
        repeating: false,
    };
    fill(scene, Circle::new(middle, r * 1.8).to_path(0.1), glow);
    fill(
        scene,
        Circle::new(middle, r).to_path(0.1),
        Brush::Solid(rgba(0xffe2a0, a)),
    );
}

fn sea(scene: &mut CanvasScene, node: &SceneNode, a: f32, phase: f64) {
    let brush = linear(
        node.y,
        node.y + node.h,
        vec![(0.0, rgba(0x2f6f95, a)), (1.0, rgba(0x0c2340, a))],
    );
    fill(scene, rect(node).to_path(0.1), brush);
    for band in 0..5 {
        let y = node.y + 26.0 + f64::from(band) * 52.0;
        let mut wave = BezPath::new();
        let step = 80.0;
        let shift = (phase + f64::from(band) * 0.7).sin() * 18.0;
        wave.move_to((node.x - step + shift, y));
        let mut x = node.x - step + shift;
        while x < node.x + node.w + step {
            wave.quad_to((x + step / 2.0, y - 7.0), (x + step, y));
            x += step;
        }
        let alpha = (0.32 - f32::from(band as u8) * 0.04) * a;
        scene.push(
            ShapeBuilder::new(wave)
                .stroke(Brush::Solid(rgba(0xcfe8f5, alpha)), 2.0)
                .build(),
        );
    }
}

fn lighthouse(scene: &mut CanvasScene, node: &SceneNode, place: Affine, a: f32) {
    let (x, y, w, h) = (node.x, node.y, node.w, node.h);
    let mut rock = BezPath::new();
    rock.move_to((x - 40.0, y + h + 20.0));
    rock.quad_to((x + w / 2.0, y + h - 30.0), (x + w + 50.0, y + h + 20.0));
    rock.close_path();
    rock.apply_affine(place);
    fill(scene, rock, Brush::Solid(rgba(0x2b2f3a, a)));

    let tower = |top: f64, bottom: f64| {
        let narrow = |t: f64| 0.18 * w * (1.0 - (t - y) / h);
        let mut path = BezPath::new();
        path.move_to((x + narrow(top), top));
        path.line_to((x + w - narrow(top), top));
        path.line_to((x + w - narrow(bottom), bottom));
        path.line_to((x + narrow(bottom), bottom));
        path.close_path();
        path.apply_affine(place);
        path
    };
    let body = y + 0.22 * h;
    fill(scene, tower(body, y + h), Brush::Solid(rgba(0xf2ede1, a)));
    for band in 0..3 {
        let top = body + f64::from(band) * 0.26 * h + 0.06 * h;
        fill(
            scene,
            tower(top, top + 0.09 * h),
            Brush::Solid(rgba(0xc8423b, a)),
        );
    }
    let mut lamp = RoundedRect::new(x + 0.2 * w, y + 0.06 * h, x + 0.8 * w, body, 4.0).to_path(0.1);
    lamp.apply_affine(place);
    fill(scene, lamp, Brush::Solid(rgba(0x2b2d42, a)));
    let mut light = Circle::new((x + w / 2.0, y + 0.14 * h), 0.16 * w).to_path(0.1);
    light.apply_affine(place);
    fill(scene, light, Brush::Solid(rgba(0xffe08a, a)));
    let mut cap = BezPath::new();
    cap.move_to((x + 0.12 * w, y + 0.06 * h));
    cap.line_to((x + w / 2.0, y - 0.04 * h));
    cap.line_to((x + 0.88 * w, y + 0.06 * h));
    cap.close_path();
    cap.apply_affine(place);
    fill(scene, cap, Brush::Solid(rgba(0x8c2f2a, a)));
}

fn gulls(scene: &mut CanvasScene, node: &SceneNode, place: Affine, a: f32) {
    const BIRDS: [(f64, f64, f64); 6] = [
        (0.08, 0.30, 1.0),
        (0.22, 0.12, 0.8),
        (0.40, 0.42, 1.2),
        (0.58, 0.20, 0.7),
        (0.74, 0.55, 0.9),
        (0.90, 0.28, 0.6),
    ];
    for (fx, fy, size) in BIRDS {
        let (cx, cy) = (node.x + fx * node.w, node.y + fy * node.h);
        let span = 22.0 * size;
        let mut bird = BezPath::new();
        bird.move_to((cx - span, cy - 6.0 * size));
        bird.quad_to((cx - span / 2.0, cy - 12.0 * size), (cx, cy));
        bird.quad_to(
            (cx + span / 2.0, cy - 12.0 * size),
            (cx + span, cy - 6.0 * size),
        );
        bird.apply_affine(place);
        scene.push(
            ShapeBuilder::new(bird)
                .stroke(Brush::Solid(rgba(0x22263a, 0.85 * a)), 3.0)
                .build(),
        );
    }
}

fn plate(scene: &mut CanvasScene, node: &SceneNode, place: Affine, a: f32) {
    let mut path = RoundedRect::from_rect(rect(node), 12.0).to_path(0.1);
    path.apply_affine(place);
    let focused = node.name == "PlayButton";
    let tone = if focused {
        rgba(0xf6c177, 0.92 * a)
    } else {
        rgba(0x0c2340, 0.62 * a)
    };
    scene.push(
        ShapeBuilder::new(path.clone())
            .fill(Brush::Solid(tone))
            .build(),
    );
    scene.push(
        ShapeBuilder::new(path)
            .stroke(Brush::Solid(rgba(0xf2ede1, 0.55 * a)), 2.0)
            .build(),
    );
}

/// The topmost node under a point of the scene, ignoring the scene and its camera.
pub fn pick(nodes: &[SceneNode], x: f64, y: f64) -> Option<u32> {
    nodes
        .iter()
        .rev()
        .filter(|n| n.visible && !matches!(n.kind, NodeKind::Scene | NodeKind::Camera))
        .find(|n| x >= n.x && x <= n.x + n.w && y >= n.y && y <= n.y + n.h)
        .map(|n| n.id)
}
