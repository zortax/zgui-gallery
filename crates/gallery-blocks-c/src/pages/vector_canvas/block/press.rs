//! What a press on the canvas starts, by the tool in use, Space, and what the press landed on.

use zgui::prelude::*;

use super::gesture::Gesture;
use super::shape::Kind;
use super::studio::{Press, Studio};
use super::targets::surroundings;
use super::tool::Tool;
use super::tree;

/// Starts what a press at `at`, in canvas pixels, on the layer it `landed` on, means. The middle button, the Hand tool and a
/// held Space pan; a drawing tool draws; the pen places a point; otherwise the press picks what
/// it landed on and moves the selection, or starts a rubber band over empty canvas.
pub fn press(
    studio: Studio,
    at: (f64, f64),
    landed: Option<Press>,
    modifiers: Modifiers,
    middle: bool,
) -> Option<Gesture> {
    let camera = studio.camera.get_untracked();
    let world = camera.to_world(at);
    let tool = studio.tool.get_untracked();
    if middle || tool == Tool::Hand || studio.spacebar.get_untracked() {
        return Some(Gesture::Pan {
            from: at,
            start: camera,
        });
    }
    if let Some(kind) = tool.draws() {
        return Some(Gesture::Draw {
            kind,
            from: world,
            id: None,
        });
    }
    if tool == Tool::Pen {
        pen_point(studio, world, camera.zoom);
        return None;
    }

    let shapes = studio.shapes.get_untracked();
    let shift = modifiers.shift();
    // What the press picks: the outermost group around the shape hit, or with Ctrl the shape
    // itself. A frame's own body starts a rubber band; its name above it picks it.
    let picked = landed.and_then(|Press { id, label }| {
        let target = if modifiers.control() || label {
            id
        } else {
            tree::click_target(&shapes, id)
        };
        let shape = tree::find(&shapes, target)?;
        let body = shape.kind == Kind::Frame && shape.parent.is_none() && !label;
        (!tree::locked(&shapes, target)).then_some((target, body))
    });
    let Some((target, false)) = picked else {
        return Some(Gesture::Marquee {
            from: world,
            base: if shift {
                studio.selection.get_untracked()
            } else {
                Vec::new()
            },
            additive: shift,
            frame: picked.map(|p| p.0),
            moved: false,
        });
    };

    let mut narrow = None;
    if shift {
        studio.toggle_selected(target);
        if !studio.is_selected_untracked(target) {
            return None;
        }
    } else if studio.is_selected_untracked(target) {
        narrow = Some(target);
    } else {
        studio.select_only(vec![target]);
    }
    let roots: Vec<u32> = tree::roots(&shapes, &studio.selection.get_untracked())
        .into_iter()
        .filter(|&id| !tree::locked(&shapes, id))
        .collect();
    let start = tree::bounds(&shapes, &roots)?;
    let (targets, neighbours, frame) = surroundings(&shapes, &roots);
    Some(Gesture::Move {
        from: world,
        base: shapes,
        roots,
        start,
        targets,
        neighbours,
        frame,
        moved: false,
        narrow,
    })
}

/// Adds a pen point, or closes the shape when the click is back on the first point.
fn pen_point(studio: Studio, world: (f64, f64), zoom: f64) {
    let points = studio.pen.get_untracked();
    let closes = points.len() >= 3
        && points
            .first()
            .is_some_and(|p| (p.0 - world.0).hypot(p.1 - world.1) * zoom <= 8.0);
    if closes {
        studio.finish_pen(true);
    } else {
        studio.pen.update(|p| p.push(world));
    }
}
