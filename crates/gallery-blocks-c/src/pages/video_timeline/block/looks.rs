//! The test pattern each source plays as: a picture worked out pixel by pixel from where the
//! pixel is and which source frame it is, with the clip's name and its timecode burnt in. All
//! positions are in pixels of the 1920 × 1080 frame.

use super::data::MEDIA;
use super::glyphs::Line;
use super::media::{Look, Media};
use super::scenes::{self, Rgb, mix};
use super::timecode;

pub const WIDTH: f32 = 1920.0;
pub const HEIGHT: f32 = 1080.0;

/// A box of colour under burnt-in text.
#[derive(Clone, Debug)]
struct Plate {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    colour: Rgb,
    alpha: f32,
}

impl Plate {
    fn around(line: &Line, width: f32, pad: f32, alpha: f32) -> Self {
        let (x, y) = line.bounds();
        Self {
            x0: x - pad,
            y0: y - pad,
            x1: x + width + pad,
            y1: y + line.height() + pad,
            colour: [0.0; 3],
            alpha,
        }
    }

    fn holds(&self, u: f32, v: f32) -> bool {
        (self.x0..self.x1).contains(&u) && (self.y0..self.y1).contains(&v)
    }
}

/// One source frame, ready to be sampled.
pub struct Pattern {
    media: &'static Media,
    /// The source frame, as a float for the motion.
    t: f32,
    plates: Vec<Plate>,
    lines: Vec<(Line, Rgb, f32)>,
}

impl Pattern {
    pub fn new(media: usize, frame: i64) -> Self {
        let media = &MEDIA[media];
        let mut pattern = Self {
            media,
            t: frame as f32,
            plates: Vec::new(),
            lines: Vec::new(),
        };
        let white = [1.0; 3];
        match media.look {
            Look::Title => {
                let [title, credit] = media.lines;
                pattern.text(Line::centred(title, WIDTH / 2.0, 440.0, 14.0), white, 1.0);
                pattern.text(Line::centred(credit, WIDTH / 2.0, 600.0, 5.0), white, 0.8);
            }
            Look::Strap => {
                let [name, role] = media.lines;
                pattern.plates.push(Plate {
                    x0: 120.0,
                    y0: 740.0,
                    x1: 900.0,
                    y1: 900.0,
                    colour: [0.06, 0.07, 0.1],
                    alpha: 0.82,
                });
                pattern.plates.push(Plate {
                    x0: 120.0,
                    y0: 740.0,
                    x1: 136.0,
                    y1: 900.0,
                    colour: media.rgb(0),
                    alpha: 1.0,
                });
                pattern.text(Line::new(name, 172.0, 764.0, 9.0), white, 1.0);
                pattern.text(Line::new(role, 172.0, 846.0, 4.0), white, 0.75);
            }
            Look::Wave => {}
            Look::Horizon | Look::Bars | Look::Rings => {
                let name = media.name;
                let label = Line::new(name, 64.0, 60.0, 5.0);
                pattern
                    .plates
                    .push(Plate::around(&label, Line::width(name, 5.0), 16.0, 0.55));
                pattern.text(label, white, 1.0);
                let tc = timecode::span(media.tc + frame);
                let burnt = Line::centred(&tc, WIDTH / 2.0, 950.0, 8.0);
                pattern
                    .plates
                    .push(Plate::around(&burnt, Line::width(&tc, 8.0), 18.0, 0.7));
                pattern.text(burnt, white, 1.0);
            }
        }
        pattern
    }

    fn text(&mut self, line: Line, colour: Rgb, alpha: f32) {
        self.lines.push((line, colour, alpha));
    }

    /// The colour and coverage at a point of the frame.
    pub fn sample(&self, u: f32, v: f32) -> (Rgb, f32) {
        let (mut rgb, mut alpha) = match self.media.look {
            Look::Horizon => (scenes::horizon(self.media, self.t, u, v), 1.0),
            Look::Bars => (scenes::bars(self.t, u, v), 1.0),
            Look::Rings => (scenes::rings(self.media, self.t, u, v), 1.0),
            Look::Title | Look::Strap | Look::Wave => ([0.0; 3], 0.0),
        };
        for plate in self.plates.iter().filter(|p| p.holds(u, v)) {
            rgb = mix(rgb, plate.colour, plate.alpha);
            alpha = alpha + plate.alpha * (1.0 - alpha);
        }
        for (line, colour, a) in &self.lines {
            if line.ink(u, v) {
                rgb = mix(rgb, *colour, *a);
                alpha = alpha + a * (1.0 - alpha);
            }
        }
        (rgb, alpha)
    }
}
