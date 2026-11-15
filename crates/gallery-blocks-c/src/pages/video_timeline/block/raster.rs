//! Rendering a picture into RGBA bytes on the producer thread. Every layer is placed by its
//! transform: each output pixel is mapped back into the layer's own frame and sampled there,
//! so rotation and zoom cost no more than a straight copy. Each pixel averages four samples,
//! which keeps the burnt-in lettering and the edges smooth at any size.

use super::looks::{HEIGHT, Pattern, WIDTH};
use super::program::Picture;

/// Fills `out` with `picture` at `width` × `height` pixels.
pub fn render(picture: &Picture, width: u32, height: u32, out: &mut Vec<u8>) {
    out.clear();
    out.resize((width * height * 4) as usize, 0);
    let (sx, sy) = (WIDTH / width as f32, HEIGHT / height as f32);
    let layers: Vec<(Pattern, Mapping, f32)> = picture
        .layers
        .iter()
        .map(|l| {
            let fx = l.fx;
            let mapping = Mapping::new(
                fx.x as f32,
                fx.y as f32,
                fx.zoom as f32 / 100.0,
                (fx.rotation as f32).to_radians(),
            );
            (
                Pattern::new(l.media, l.frame),
                mapping,
                fx.opacity as f32 / 100.0,
            )
        })
        .collect();
    const OFFSETS: [(f32, f32); 4] = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)];
    for py in 0..height {
        for px in 0..width {
            let mut sum = [0.0_f32; 3];
            for (dx, dy) in OFFSETS {
                let (x, y) = ((px as f32 + dx) * sx, (py as f32 + dy) * sy);
                let rgb = composite(&layers, x, y);
                for (s, c) in sum.iter_mut().zip(rgb) {
                    *s += c / OFFSETS.len() as f32;
                }
            }
            let at = ((py * width + px) * 4) as usize;
            for (i, c) in sum.into_iter().enumerate() {
                out[at + i] = (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
            out[at + 3] = 255;
        }
    }
}

/// The layers at one point of the frame, over black.
fn composite(layers: &[(Pattern, Mapping, f32)], x: f32, y: f32) -> [f32; 3] {
    let mut rgb = [0.0_f32; 3];
    for (pattern, mapping, opacity) in layers {
        let (u, v) = mapping.source(x, y);
        if !(0.0..WIDTH).contains(&u) || !(0.0..HEIGHT).contains(&v) {
            continue;
        }
        let (colour, coverage) = pattern.sample(u, v);
        let a = coverage * opacity;
        for (out, c) in rgb.iter_mut().zip(colour) {
            *out += (c - *out) * a;
        }
    }
    rgb
}

/// From a point of the output frame back to the layer's own frame: undo the offset, the turn
/// and the zoom about the centre. Y goes up, as in an editor's inspector.
struct Mapping {
    tx: f32,
    ty: f32,
    cos: f32,
    sin: f32,
    inverse_zoom: f32,
}

impl Mapping {
    fn new(x: f32, y: f32, zoom: f32, angle: f32) -> Self {
        Self {
            tx: WIDTH / 2.0 + x,
            ty: HEIGHT / 2.0 - y,
            cos: angle.cos(),
            sin: angle.sin(),
            inverse_zoom: 1.0 / zoom.max(0.01),
        }
    }

    fn source(&self, x: f32, y: f32) -> (f32, f32) {
        let (dx, dy) = (x - self.tx, y - self.ty);
        let u = (self.cos * dx - self.sin * dy) * self.inverse_zoom;
        let v = (self.sin * dx + self.cos * dy) * self.inverse_zoom;
        (WIDTH / 2.0 + u, HEIGHT / 2.0 + v)
    }
}
