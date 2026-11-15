//! What a press on the canvas starts, how a drag continues it, and what the release finishes.

use zgui::prelude::*;

use super::camera::Camera;
use super::paint::Shape;
use super::raster::{self, Px, PxRect};
use super::sprite::{CLEAR, Cel, SIZE};
use super::studio::{Drag, Studio};
use super::tool::Tool;

pub enum Gesture {
    Pan {
        from: (f64, f64),
        start: Camera,
    },
    /// Pencil or eraser: the last pixel painted, which the next sample draws a line from.
    Paint {
        ink: u8,
        last: Px,
    },
    Shape {
        shape: Shape,
        ink: u8,
        from: Px,
    },
    Pick {
        secondary: bool,
    },
    Select {
        from: Px,
        moved: bool,
    },
    /// Moving the selected pixels: where the press landed and where the selection was then,
    /// and the cel the pixels were lifted from with where they were lifted.
    Move {
        from: Px,
        start: PxRect,
        base: Cel,
        lifted: PxRect,
    },
}

impl Gesture {
    pub fn drag(&self) -> Option<Drag> {
        match self {
            Gesture::Pan { .. } => Some(Drag::Pan),
            Gesture::Paint { .. } | Gesture::Shape { .. } => Some(Drag::Draw),
            Gesture::Select { .. } => Some(Drag::Select),
            Gesture::Move { .. } => Some(Drag::Move),
            Gesture::Pick { .. } => None,
        }
    }
}

/// Starts what a press at `at`, in stage pixels, means. The middle button and a held Space pan;
/// Alt picks a colour; otherwise the tool decides, the right button painting with the
/// secondary colour.
pub fn press(studio: Studio, at: (f64, f64), button: PointerButton, alt: bool) -> Option<Gesture> {
    let camera = studio.camera.get_untracked();
    if button == PointerButton::Middle || studio.spacebar.get_untracked() {
        return Some(Gesture::Pan {
            from: at,
            start: camera,
        });
    }
    let secondary = button == PointerButton::Secondary;
    let px = camera.to_pixel(at);
    let tool = if alt {
        Tool::Eyedropper
    } else {
        studio.tool.get_untracked()
    };
    match tool {
        Tool::Eyedropper => {
            studio.pick(px, secondary);
            return Some(Gesture::Pick { secondary });
        }
        Tool::Select => {
            let grabbed = studio.selection.get_untracked().filter(|r| r.contains(px));
            return match grabbed {
                Some(rect) if !secondary => match studio.blocked() {
                    Some(reason) => {
                        studio.notify(reason);
                        None
                    }
                    None => studio.lift(rect).map(|(base, lifted)| Gesture::Move {
                        from: px,
                        start: rect,
                        base,
                        lifted,
                    }),
                },
                _ => Some(Gesture::Select {
                    from: inside(px),
                    moved: false,
                }),
            };
        }
        _ => {}
    }
    if let Some(reason) = studio.blocked() {
        studio.notify(reason);
        return None;
    }
    let ink = if tool == Tool::Eraser {
        CLEAR
    } else {
        studio.ink(secondary)
    };
    match tool {
        Tool::Fill => {
            studio.fill(px, ink);
            studio.commit();
            None
        }
        Tool::Line | Tool::Rectangle => {
            let shape = if tool == Tool::Line {
                Shape::Line
            } else {
                Shape::Rectangle
            };
            studio.preview_shape(shape, px, px, false, ink);
            Some(Gesture::Shape {
                shape,
                ink,
                from: px,
            })
        }
        _ => {
            studio.stroke(&[px], ink);
            Some(Gesture::Paint { ink, last: px })
        }
    }
}

/// Continues a gesture. `path` is every pointer position since the last event, oldest first
/// and ending with the current one, in stage pixels.
pub fn drag(studio: Studio, gesture: &mut Gesture, path: &[(f64, f64)], shift: bool) {
    let camera = studio.camera.get_untracked();
    let Some(&now) = path.last() else { return };
    let px = camera.to_pixel(now);
    match gesture {
        Gesture::Pan { from, start } => {
            let moved = Camera {
                x: (start.x + now.0 - from.0).round(),
                y: (start.y + now.1 - from.1).round(),
                ..*start
            };
            Studio::put(studio.camera, moved);
        }
        Gesture::Paint { ink, last } => {
            // Every sample the pointer passed through, joined by lines, so a fast stroke has
            // no gaps between the frames' positions.
            let mut line = Vec::new();
            for &sample in path {
                let to = camera.to_pixel(sample);
                if to != *last {
                    line.extend(raster::line(*last, to).into_iter().skip(1));
                    *last = to;
                }
            }
            if !line.is_empty() {
                studio.stroke(&line, *ink);
            }
        }
        Gesture::Shape { shape, ink, from } => {
            studio.preview_shape(*shape, *from, px, shift, *ink);
        }
        Gesture::Pick { secondary } => studio.pick(px, *secondary),
        Gesture::Select { from, moved } => {
            let to = inside(px);
            if to != *from || *moved {
                *moved = true;
                studio.select(Some(PxRect::spanning(*from, to)));
            }
        }
        Gesture::Move {
            from,
            start,
            base,
            lifted,
        } => {
            let dx = start.x - lifted.x + px.0 - from.0;
            let dy = start.y - lifted.y + px.1 - from.1;
            studio.shift_selection(base, *lifted, dx, dy);
        }
    }
}

/// Finishes a gesture: a stroke, a shape or a move becomes one step of undo, and a click with
/// the marquee that did not drag drops the selection.
pub fn release(studio: Studio, gesture: Gesture) {
    match gesture {
        Gesture::Paint { .. } => studio.commit(),
        Gesture::Move {
            start,
            base,
            lifted,
            ..
        } => {
            studio.settle(base, lifted);
            studio.commit_move(start);
        }
        Gesture::Shape { .. } => {
            studio.place_pending();
            studio.commit();
        }
        Gesture::Select { moved: false, .. } => studio.deselect(),
        Gesture::Select { .. } | Gesture::Pan { .. } | Gesture::Pick { .. } => {}
    }
}

/// The nearest pixel on the canvas.
fn inside((x, y): Px) -> Px {
    let last = SIZE as i32 - 1;
    (x.clamp(0, last), y.clamp(0, last))
}
