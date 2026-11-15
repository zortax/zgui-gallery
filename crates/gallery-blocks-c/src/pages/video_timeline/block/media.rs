//! The sources in the media bin.

/// What a source holds.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Kind {
    Video,
    Audio,
    Title,
}

/// How a source's stand-in picture is drawn: the viewer's test patterns and the thumbnails.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Look {
    /// A horizon: sky, sea and a sun that crosses the frame.
    Horizon,
    /// Colour bars with a ring sweeping over them.
    Bars,
    /// Concentric rings around a drifting centre, with a turning square.
    Rings,
    /// White lettering in the middle of a transparent frame.
    Title,
    /// A name strap in the lower third.
    Strap,
    /// Sound only.
    Wave,
}

/// The shape of a sound's level over time.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Sound {
    /// Speech: phrases and pauses.
    Speech,
    /// A score: a steady pulse that swells.
    Music,
    /// Room tone: low and even.
    Ambience,
}

/// One source. Durations and in points are frames at the project's rate.
#[derive(Debug)]
pub struct Media {
    pub name: &'static str,
    pub kind: Kind,
    pub frames: i64,
    /// The stretch that goes to the timeline when the source is dragged in: an in point and a
    /// length, as marked when it was logged.
    pub take: (i64, i64),
    /// Recorded with sound: a video clip brings a linked sound clip.
    pub sound: Option<Sound>,
    pub look: Look,
    /// Three colours the stand-in picture is painted with, as `0xRRGGBB`.
    pub colours: [u32; 3],
    /// The camera's timecode at the first frame.
    pub tc: i64,
    /// The text a title shows, a line each.
    pub lines: [&'static str; 2],
}

impl Media {
    /// The level of the sound at each frame, from 0 to 1, made up from the name so it is the
    /// same every time.
    pub fn levels(&self) -> Vec<f32> {
        let Some(sound) = self.sound else {
            return Vec::new();
        };
        let mut seed = self
            .name
            .bytes()
            .fold(0x9e37_79b9_u32, |h, b| h.rotate_left(5) ^ u32::from(b));
        let mut noise = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed % 1000) as f32 / 1000.0
        };
        let mut phrase = 0.0_f32;
        (0..self.frames)
            .map(|f| {
                let t = f as f32;
                let level = match sound {
                    Sound::Speech => {
                        // A phrase is a second or two of syllables, then a breath.
                        if f % 12 == 0 {
                            phrase = if noise() < 0.22 {
                                0.0
                            } else {
                                0.45 + noise() * 0.5
                            };
                        }
                        let syllable = (t * 1.9).sin().abs();
                        phrase * (0.35 + 0.65 * syllable) * (0.8 + 0.2 * noise())
                    }
                    Sound::Music => {
                        let beat = 1.0 - (f % 12) as f32 / 12.0;
                        let swell = 0.55 + 0.35 * (t / 190.0).sin();
                        swell * (0.45 + 0.4 * beat * beat) + 0.08 * noise()
                    }
                    Sound::Ambience => 0.18 + 0.08 * (t / 37.0).sin() + 0.12 * noise(),
                };
                level.clamp(0.02, 1.0)
            })
            .collect()
    }

    /// A colour as sRGB channels from 0 to 1.
    pub fn rgb(&self, at: usize) -> [f32; 3] {
        let c = self.colours[at];
        [
            ((c >> 16) & 0xff) as f32 / 255.0,
            ((c >> 8) & 0xff) as f32 / 255.0,
            (c & 0xff) as f32 / 255.0,
        ]
    }

    /// The colour as CSS.
    pub fn css(&self, at: usize) -> String {
        format!("#{:06x}", self.colours[at])
    }
}
