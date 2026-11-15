//! The pictures inside clips on the timeline, as canvas shapes built once when a clip appears.
//! A video clip shows a strip of thumbnails and a sound clip its waveform; a zoom or a trim only
//! changes the canvas's view transform, so neither builds a shape again.

use zgui::canvas::zgui_color::Color;
use zgui::canvas::{Brush, Shape, ShapeBuilder};
use zgui::elements::kurbo::{BezPath, Circle, Point, Rect, Shape as _};

use super::media::{Look, Media};

/// A thumbnail is this many units wide and high; the canvas scales a unit to its height / 9.
pub const TILE_W: f64 = 16.0;
pub const TILE_H: f64 = 9.0;
/// Enough thumbnails for the longest clip at the closest zoom.
const TILES: usize = 64;

fn colour([r, g, b]: [f32; 3], alpha: f32) -> Brush {
    Brush::Solid(Color::srgb(r, g, b, alpha))
}

fn fill(path: BezPath, brush: Brush) -> Shape {
    ShapeBuilder::new(path).fill(brush).build()
}

/// One rectangle in every tile, as one path.
fn every_tile(rect: impl Fn(f64) -> Rect) -> BezPath {
    let mut path = BezPath::new();
    for i in 0..TILES {
        path.extend(rect(i as f64 * TILE_W).path_elements(0.1));
    }
    path
}

/// A strip of thumbnails of a video source, left to right. Each paint is one path across every
/// tile, so the strip is a handful of shapes however long it is.
pub fn filmstrip(media: &Media) -> Vec<Shape> {
    let (a, b, c) = (media.rgb(0), media.rgb(1), media.rgb(2));
    let length = TILES as f64 * TILE_W;
    let mut shapes = Vec::new();
    match media.look {
        Look::Horizon => {
            let sky = Rect::new(0.0, 0.0, length, 5.6).to_path(0.1);
            shapes.push(fill(
                sky,
                Brush::Linear {
                    start: Point::new(0.0, 0.0),
                    end: Point::new(0.0, 5.6),
                    stops: vec![
                        (0.0, Color::srgb(a[0], a[1], a[2], 1.0)),
                        (1.0, Color::srgb(b[0], b[1], b[2], 1.0)),
                    ],
                    repeating: false,
                },
            ));
            shapes.push(fill(
                Rect::new(0.0, 5.6, length, TILE_H).to_path(0.1),
                colour(c, 1.0),
            ));
            // The sun sits a little further along in each thumbnail, as it does in the shot.
            let mut suns = BezPath::new();
            for i in 0..TILES {
                let x = i as f64 * TILE_W + 3.0 + (i * 3 % 10) as f64;
                suns.extend(Circle::new((x, 3.2), 1.1).path_elements(0.05));
            }
            shapes.push(fill(suns, colour([1.0, 0.96, 0.86], 0.95)));
        }
        Look::Bars => {
            const BARS: [[f32; 3]; 7] = [
                [0.75, 0.75, 0.75],
                [0.75, 0.75, 0.0],
                [0.0, 0.75, 0.75],
                [0.0, 0.75, 0.0],
                [0.75, 0.0, 0.75],
                [0.75, 0.0, 0.0],
                [0.0, 0.0, 0.75],
            ];
            let bar = TILE_W / 7.0;
            for (n, rgb) in BARS.into_iter().enumerate() {
                let x0 = n as f64 * bar;
                shapes.push(fill(
                    every_tile(|x| Rect::new(x + x0, 0.0, x + x0 + bar, 6.0)),
                    colour(rgb, 1.0),
                ));
            }
            shapes.push(fill(
                Rect::new(0.0, 6.0, length, TILE_H).to_path(0.1),
                colour([0.07; 3], 1.0),
            ));
        }
        Look::Rings | Look::Title | Look::Strap | Look::Wave => {
            shapes.push(fill(
                Rect::new(0.0, 0.0, length, TILE_H).to_path(0.1),
                colour(a, 1.0),
            ));
            let mut rings = BezPath::new();
            for i in 0..TILES {
                let centre = (i as f64 * TILE_W + 6.0 + (i * 2 % 5) as f64, 4.5);
                for r in [3.6, 2.6, 1.4, 0.6] {
                    rings.extend(Circle::new(centre, r).path_elements(0.05));
                }
            }
            shapes.push(
                ShapeBuilder::new(rings)
                    .fill_even_odd(colour(b, 0.9))
                    .build(),
            );
            shapes.push(fill(
                every_tile(|x| Rect::new(x + 11.5, 1.5, x + 14.5, 4.5)),
                colour(c, 0.9),
            ));
        }
    }
    // A dark line between thumbnails.
    shapes.push(fill(
        every_tile(|x| Rect::new(x + TILE_W - 0.25, 0.0, x + TILE_W, TILE_H)),
        colour([0.0; 3], 0.55),
    ));
    shapes
}

/// A source's waveform as one filled shape, a unit a frame across and from −1 to 1 down, in the
/// colour the canvas inherits.
pub fn waveform(media: &Media) -> Vec<Shape> {
    let levels = media.levels();
    if levels.is_empty() {
        return Vec::new();
    }
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    for (f, level) in levels.iter().enumerate() {
        path.line_to((f as f64, -f64::from(*level)));
    }
    for (f, level) in levels.iter().enumerate().rev() {
        path.line_to((f as f64 + 1.0, f64::from(*level)));
    }
    path.close_path();
    vec![fill(path, Brush::Inherited { alpha: 0.85 })]
}
