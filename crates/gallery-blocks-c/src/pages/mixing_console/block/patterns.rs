//! What each part plays, as an envelope: how loud its source is at a point in the song, as a
//! linear amplitude before the fader. Everything is a function of the playhead in beats, so the
//! meters move in time with the counter and keep time when the tempo changes.

use std::f64::consts::PI;

use super::data::Part;

/// The amplitude of `part` at `beats`.
pub fn envelope(part: Part, beats: f64) -> f64 {
    let bar = (beats / 4.0).floor() as i64;
    let in_bar = beats.rem_euclid(4.0);
    match part {
        // Four on the floor, with a short decay.
        Part::Kick => 0.55 * (-beats.fract() * 6.5).exp(),
        // The backbeat on two and four, and a ghost note before the next bar.
        Part::Snare => {
            let since = in_bar.rem_euclid(2.0) - 1.0;
            let ghost = (in_bar - 3.75).max(-1.0);
            let hit = if since >= 0.0 {
                0.82 * (-since * 5.0).exp()
            } else {
                0.0
            };
            let ghost = if ghost >= 0.0 {
                0.16 * (-ghost * 14.0).exp()
            } else {
                0.0
            };
            hit.max(ghost)
        }
        // Sixteenths, accented on the off-beat eighths.
        Part::Hats => {
            let sixteenth = (beats * 4.0).floor() as i64;
            let accent = [0.10, 0.06, 0.24, 0.06][sixteenth.rem_euclid(4) as usize];
            accent * (-(beats * 4.0).fract() * 3.2).exp()
        }
        // A sixteen-step eighth-note line with rests; held notes sustain.
        Part::Bass => {
            const LINE: [bool; 16] = [
                true, false, true, true, false, true, true, false, true, false, true, true, true,
                false, true, false,
            ];
            let step = (beats * 2.0).floor() as i64;
            let since = (beats * 2.0).fract();
            if LINE[step.rem_euclid(16) as usize] {
                0.42 * (0.55 + 0.45 * (-since * 3.0).exp())
            } else {
                0.42 * 0.08 * (-since * 6.0).exp()
            }
        }
        // A chord every half bar, left to ring.
        Part::Keys => {
            let since = beats.rem_euclid(2.0);
            0.3 * (0.32 + 0.68 * (-since * 1.3).exp())
        }
        // A slow swell over four bars.
        Part::Pad => {
            let swell = 0.68 + 0.32 * (2.0 * PI * beats / 16.0).sin();
            0.24 * swell * (0.92 + 0.08 * (PI * beats).sin())
        }
        // Phrases of three bars and a bar's rest, sung in eighth-note syllables, with a breath
        // at the end of each bar.
        Part::Lead => {
            if bar.rem_euclid(4) == 3 {
                return 0.004;
            }
            let syllable = (PI * (beats * 2.0).fract()).sin().max(0.0).powf(0.6);
            let breath = if in_bar > 3.5 { 0.12 } else { 1.0 };
            let lift = 0.86 + 0.14 * (bar.rem_euclid(3) as f64) / 2.0;
            0.4 * lift * breath * (0.42 + 0.58 * syllable)
        }
        // Harmonies on the second half of each eight-bar section.
        Part::Backing => {
            if bar.rem_euclid(8) < 4 {
                return 0.0;
            }
            let syllable = (PI * beats.fract()).sin().max(0.0);
            0.22 * (0.55 + 0.45 * syllable)
        }
        // The return and the master carry what the others send them.
        Part::Return | Part::Master => 0.0,
    }
}
