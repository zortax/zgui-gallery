//! Edits as plain operations on the list of clips. They know nothing of signals, so the editor
//! runs them inside one `update` and an edit is one change.

use super::clip::{Clip, Track};

/// The shortest a trim leaves a clip, in frames.
pub const MIN_LEN: i64 = 6;

/// A source of ids for clips an edit creates.
pub type Fresh<'a> = &'a mut dyn FnMut() -> u32;

/// Cuts every clip that `cut` picks and that runs across frame `at` in two. A pair of linked
/// clips cut at the same frame stays linked, half to half. Returns the ids of the right halves.
pub fn split(
    clips: &mut Vec<Clip>,
    at: i64,
    cut: impl Fn(&Clip) -> bool,
    fresh: Fresh,
) -> Vec<u32> {
    let mut halves = Vec::new();
    for i in 0..clips.len() {
        let c = clips[i];
        if !cut(&c) || at <= c.start || at >= c.end() {
            continue;
        }
        let right = Clip {
            id: fresh(),
            start: at,
            len: c.end() - at,
            src_in: c.source_at(at),
            link: None,
            ..c
        };
        clips[i].len = at - c.start;
        halves.push((c.id, right.id));
        clips.push(right);
    }
    // Link the right halves of linked left halves.
    for &(left, right) in &halves {
        let partner = clips.iter().find(|c| c.id == left).and_then(|c| c.link);
        let twin = partner.and_then(|p| halves.iter().find(|(l, _)| *l == p).map(|(_, r)| *r));
        if let Some(c) = clips.iter_mut().find(|c| c.id == right) {
            c.link = twin;
        }
    }
    halves.into_iter().map(|(_, right)| right).collect()
}

/// Takes clips out, and unlinks whatever they were linked to.
pub fn remove(clips: &mut Vec<Clip>, ids: &[u32]) {
    clips.retain(|c| !ids.contains(&c.id));
    for c in clips.iter_mut() {
        if c.link.is_some_and(|l| ids.contains(&l)) {
            c.link = None;
        }
    }
}

/// Clears frames `a..b` of `track` for a clip landing there, as an overwrite edit does: clips
/// wholly inside go, and clips across an end are trimmed back to it. The clips in `keep` are
/// the ones landing and are left alone.
pub fn overwrite(clips: &mut Vec<Clip>, track: Track, a: i64, b: i64, keep: &[u32], fresh: Fresh) {
    let hit = |c: &Clip| c.track == track && !keep.contains(&c.id) && c.start < b && c.end() > a;
    // A clip across both ends becomes two, and the part between them goes with the rest.
    split(clips, a, |c| hit(c) && c.start < a && c.end() > b, fresh);
    let inside: Vec<u32> = clips
        .iter()
        .filter(|c| hit(c) && c.start >= a && c.end() <= b)
        .map(|c| c.id)
        .collect();
    remove(clips, &inside);
    for c in clips.iter_mut().filter(|c| hit(c)) {
        if c.start < a {
            c.len = a - c.start;
        } else {
            let cut = b - c.start;
            c.src_in += c.source_len(cut);
            c.start = b;
            c.len -= cut;
        }
    }
}

/// The tracks a ripple at `at` moves: those it starts on, and the track of every clip linked
/// to a clip that moves, so linked picture and sound stay in step. Tracks not in `open` stay.
pub fn ripple_tracks(
    clips: &[Clip],
    at: i64,
    mut tracks: Vec<Track>,
    open: &[Track],
) -> Vec<Track> {
    tracks.retain(|t| open.contains(t));
    loop {
        let partner = clips
            .iter()
            .filter(|c| tracks.contains(&c.track) && c.start >= at)
            .filter_map(|c| c.link)
            .filter_map(|id| clips.iter().find(|c| c.id == id))
            .map(|c| c.track)
            .find(|t| open.contains(t) && !tracks.contains(t));
        match partner {
            Some(track) => tracks.push(track),
            None => return tracks,
        }
    }
}

/// Moves every clip on `tracks` that starts at or after `at` left by `by`, closing a gap. When
/// the first clip to move on a track would run into one that stays, nothing moves and their
/// ids are returned.
pub fn ripple(clips: &mut [Clip], at: i64, by: i64, tracks: &[Track]) -> Result<(), (u32, u32)> {
    let blocker = tracks.iter().find_map(|&track| {
        let first = clips
            .iter()
            .filter(|c| c.track == track && c.start >= at)
            .min_by_key(|c| c.start)?;
        clips
            .iter()
            .filter(|c| c.track == track && c.start < at)
            .find(|c| c.end() > first.start - by)
            .map(|stays| (first.id, stays.id))
    });
    if let Some(blocker) = blocker {
        return Err(blocker);
    }
    for c in clips
        .iter_mut()
        .filter(|c| tracks.contains(&c.track) && c.start >= at)
    {
        c.start -= by;
    }
    Ok(())
}

/// Opens `by` frames at `at` on `tracks`, for an insert edit: clips across `at` are cut there
/// and everything after it moves right.
pub fn open_gap(clips: &mut Vec<Clip>, at: i64, by: i64, tracks: &[Track], fresh: Fresh) {
    split(clips, at, |c| tracks.contains(&c.track), fresh);
    for c in clips
        .iter_mut()
        .filter(|c| tracks.contains(&c.track) && c.start >= at)
    {
        c.start += by;
    }
}

/// The clips on `track` either side of a clip, as the frames a trim of it may reach: the end
/// of the one before and the start of the one after.
pub fn room(clips: &[Clip], clip: &Clip) -> (i64, i64) {
    let others = clips
        .iter()
        .filter(|c| c.track == clip.track && c.id != clip.id);
    let before = others
        .clone()
        .filter(|c| c.end() <= clip.start)
        .map(Clip::end)
        .max()
        .unwrap_or(0);
    let after = others
        .filter(|c| c.start >= clip.end())
        .map(|c| c.start)
        .min()
        .unwrap_or(i64::MAX);
    (before, after)
}
