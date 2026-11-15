//! Turning a frame of the sprite into canvas shapes: the checkerboard, the onion skin and every
//! visible layer at its opacity. Shapes are written in sprite pixels, one unit a pixel, and the
//! canvas's view box scales them to its size, so a zoom builds nothing.

use zgui::canvas::{Brush, CanvasScene, Shape, ShapeBuilder};
use zgui::elements::kurbo::{BezPath, Rect, Shape as _};

use super::rgb::Rgb;
use super::sprite::{CLEAR, SIZE, Sprite};
use super::studio::Pending;

/// The two greys of the transparency checkerboard. They are content, as in every pixel editor,
/// and the same in every theme.
const CHECK_LIGHT: Rgb = Rgb(0xd9dce3);
const CHECK_DARK: Rgb = Rgb(0xb3b8c4);
/// A check is this many sprite pixels on a side.
const CHECK: usize = 2;
/// The onion skin's tints, the frame before in red and the frame after in blue, and their
/// opacity in percent.
const BEFORE: Rgb = Rgb(0xe43b44);
const AFTER: Rgb = Rgb(0x0099db);
const ONION: u8 = 32;

/// Which pixels of the canvas are set: a word per row, a bit per pixel.
type Mask = [u32; SIZE];

const _: () = assert!(SIZE <= 32, "a mask row is one u32");

/// One colour of one layer, or one tinted silhouette, as one shape. Two patches are equal when
/// their pixels, colour and opacity are, whatever their shapes: a new scene takes the shape of
/// an equal patch from the scene before rather than building it again, which also keeps its
/// path's allocation, the identity the rasteriser caches it by.
#[derive(Clone, Debug)]
pub struct Patch {
    mask: Mask,
    colour: Rgb,
    /// Percent, 0 to 100.
    alpha: u8,
    shape: Shape,
}

impl PartialEq for Patch {
    fn eq(&self, other: &Self) -> bool {
        (self.mask, self.colour, self.alpha) == (other.mask, other.colour, other.alpha)
    }
}

/// What a canvas draws for one frame, bottom first. It is built in a memo, so the canvas redraws
/// only when the picture changes, and a stroke builds only the patches of the colours it
/// changed.
#[derive(Clone, PartialEq, Debug)]
pub struct Scene {
    patches: Vec<Patch>,
}

impl Scene {
    /// Frame `frame` of `sprite`, with a shape being dragged out shown on layer `active`, and
    /// the frames around it when `onion` is on. `before` is the scene this one replaces.
    pub fn build(
        sprite: &Sprite,
        frame: usize,
        active: Option<(u32, &Pending)>,
        onion: bool,
        before: Option<&Scene>,
    ) -> Self {
        let mut scene = Builder {
            before: before.map_or(&[], |b| b.patches.as_slice()),
            patches: Vec::new(),
        };
        if onion {
            let neighbours = [
                frame.checked_sub(1).map(|at| (at, BEFORE)),
                (frame + 1 < sprite.frames.len()).then_some((frame + 1, AFTER)),
            ];
            for (at, tint) in neighbours.into_iter().flatten() {
                scene.add(silhouette(sprite, at), tint, ONION);
            }
        }
        for layer in sprite.layers.iter().filter(|l| l.visible && l.opacity > 0) {
            let Some(cel) = layer.cels.get(frame) else {
                continue;
            };
            let mut masks = vec![[0; SIZE]; sprite.palette.len()];
            let mut set = |at: usize, ink: u8| {
                if let Some(mask) = masks.get_mut(usize::from(ink)) {
                    mask[at / SIZE] |= 1 << (at % SIZE);
                }
            };
            match active.filter(|(id, _)| *id == layer.id) {
                Some((_, pending)) => {
                    let mut cel = cel.clone();
                    for &at in &pending.pixels {
                        cel[at] = pending.ink;
                    }
                    cel.iter().enumerate().for_each(|(at, &ink)| set(at, ink));
                }
                None => cel.iter().enumerate().for_each(|(at, &ink)| set(at, ink)),
            }
            for (mask, colour) in masks.into_iter().zip(&sprite.palette) {
                if mask != [0; SIZE] {
                    scene.add(mask, *colour, layer.opacity);
                }
            }
        }
        Self {
            patches: scene.patches,
        }
    }
}

struct Builder<'a> {
    before: &'a [Patch],
    patches: Vec<Patch>,
}

impl Builder<'_> {
    fn add(&mut self, mask: Mask, colour: Rgb, alpha: u8) {
        let kept = self
            .before
            .iter()
            .find(|p| (p.mask, p.colour, p.alpha) == (mask, colour, alpha));
        let shape = match kept {
            Some(patch) => patch.shape.clone(),
            None => fill(runs(&mask), colour, f32::from(alpha) / 100.0),
        };
        self.patches.push(Patch {
            mask,
            colour,
            alpha,
            shape,
        });
    }
}

/// Draws the checkerboard, then `frame` over it.
pub fn draw(scene: &mut CanvasScene, backdrop: &[Shape], frame: &Scene) {
    let patches = frame.patches.iter().map(|p| &p.shape);
    for shape in backdrop.iter().chain(patches) {
        scene.push(shape.clone());
    }
}

/// The transparency checkerboard, built once per canvas.
pub fn checkerboard() -> Vec<Shape> {
    let whole = Rect::new(0.0, 0.0, SIZE as f64, SIZE as f64);
    let mut dark = BezPath::new();
    let checks = SIZE / CHECK;
    for row in 0..checks {
        for column in (row % 2..checks).step_by(2) {
            let (x, y) = ((column * CHECK) as f64, (row * CHECK) as f64);
            dark.extend(Rect::new(x, y, x + CHECK as f64, y + CHECK as f64).path_elements(0.1));
        }
    }
    vec![
        fill(whole.to_path(0.1), CHECK_LIGHT, 1.0),
        fill(dark, CHECK_DARK, 1.0),
    ]
}

/// Which pixels of a frame any visible layer covers.
fn silhouette(sprite: &Sprite, frame: usize) -> Mask {
    let mut mask = [0; SIZE];
    for cel in sprite
        .layers
        .iter()
        .filter(|l| l.visible)
        .filter_map(|l| l.cels.get(frame))
    {
        for (at, _) in cel.iter().enumerate().filter(|(_, ink)| **ink != CLEAR) {
            mask[at / SIZE] |= 1 << (at % SIZE);
        }
    }
    mask
}

/// The mask as one path, each row's run of set pixels one rectangle, so shapes stay few and
/// neighbouring pixels leave no seams between them.
fn runs(mask: &Mask) -> BezPath {
    let mut path = BezPath::new();
    for (y, &row) in mask.iter().enumerate() {
        let mut x = 0;
        while x < SIZE {
            if row & (1 << x) == 0 {
                x += 1;
                continue;
            }
            let start = x;
            while x < SIZE && row & (1 << x) != 0 {
                x += 1;
            }
            let rect = Rect::new(start as f64, y as f64, x as f64, (y + 1) as f64);
            path.extend(rect.path_elements(0.1));
        }
    }
    path
}

fn fill(path: BezPath, colour: Rgb, alpha: f32) -> Shape {
    ShapeBuilder::new(path)
        .fill(Brush::Solid(colour.color(alpha)))
        .build()
}
