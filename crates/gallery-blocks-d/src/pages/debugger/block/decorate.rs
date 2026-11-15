use std::collections::BTreeMap;
use std::ops::Range;

use zgui::prelude::*;
use zgui_editor::{Command, Decoration, EditOptions, EditorHandle, GutterMark, ScrollCmd};

use super::play_eval::PANIC_MESSAGE;
use super::session::{Phase, Reason, Session};
use super::sources::FileId;

/// The longest inline value, in characters, before it is cut with "…".
const NOTE_CHARS: usize = 32;

fn line_range(editor: &EditorHandle, line: usize) -> Range<usize> {
    editor.query(|s| {
        let rope = s.rope();
        let last = rope.len_lines().saturating_sub(1);
        let start = rope.line_to_byte(line.min(last));
        let end = rope.line_to_byte((line + 1).min(rope.len_lines()));
        start..end.max(start + 1)
    })
}

fn short(text: &str) -> String {
    if text.chars().count() <= NOTE_CHARS {
        return text.to_owned();
    }
    let cut: String = text.chars().take(NOTE_CHARS - 1).collect();
    format!("{cut}…")
}

/// What the editor of `file` draws for the session: a mark in the gutter per breakpoint, the
/// line each frame stands on with an arrow beside it, and the selected frame's locals as notes
/// after the lines that declare them. Tracked, so it is redrawn whenever any of it changes.
///
/// Returns the line the innermost frame stands on in this file, and the paint its number takes.
pub fn decorate(
    session: Session,
    file: FileId,
    editor: &EditorHandle,
) -> Option<(usize, &'static str)> {
    let active = session.breakpoints.active.get();
    let marks = session.breakpoints.list.with(|list| {
        list.iter()
            .filter(|b| b.file == file)
            .map(|b| {
                let (text, paint) = match (b.enabled && active, b.condition.is_some()) {
                    (false, _) => ("○", "dbg-bp-off"),
                    (true, true) => ("◆", "dbg-bp-cond"),
                    (true, false) => ("●", "dbg-bp"),
                };
                GutterMark::new(b.line, text, paint)
            })
            .collect()
    });
    editor.set_gutter_marks("breakpoints", marks);

    let mut bands = Vec::new();
    let mut arrows = Vec::new();
    let mut notes = Vec::new();
    let mut number = None;
    if let Phase::Paused(reason) = session.phase.get() {
        let stop = session.stop();
        let selected = session.frame.get();
        let top = stop.top_source();
        let thrown = reason == Reason::Exception;
        for (i, frame) in stop.frames.iter().enumerate() {
            let Some((f, line)) = frame.at else { continue };
            if f != file || (i != top && i != selected) {
                continue;
            }
            let (band, arrow) = match (i == top, thrown) {
                (true, true) => ("dbg-exception-line", "dbg-exception-arrow"),
                (true, false) => ("dbg-current-line", "dbg-arrow"),
                (false, _) => ("dbg-frame-line", "dbg-frame-arrow"),
            };
            let range = line_range(editor, line);
            if i == top && thrown {
                notes.push(Decoration::note(
                    range.clone(),
                    format!("panicked: {PANIC_MESSAGE}"),
                    "dbg-exception-note",
                ));
            }
            bands.push(Decoration::line_background(range, band));
            arrows.push(GutterMark::new(line, "  ▶", arrow));
            if i == top || number.is_none() {
                number = Some((line, arrow));
            }
        }
        if let Some(frame) = stop.frames.get(selected)
            && let Some((f, at)) = frame.at
            && f == file
        {
            let mut lines: BTreeMap<usize, Vec<String>> = BTreeMap::new();
            for var in frame.locals.iter() {
                if let Some(line) = var.line.filter(|l| *l <= at) {
                    let text = format!("{} = {}", var.name, short(&var.value.summary()));
                    lines.entry(line).or_default().push(text);
                }
            }
            for (line, values) in lines {
                let range = line_range(editor, line);
                notes.push(Decoration::note(
                    range,
                    values.join("  "),
                    "dbg-inline-value",
                ));
            }
        }
    }
    bands.extend(notes);
    editor.set_decorations("frames", bands);
    editor.set_gutter_marks("frames", arrows);

    // Read-only for as long as there is a program: the lines it stands on are the built ones.
    let live = session.live();
    if editor.edit_options().read_only != live {
        editor.set_edit_options(EditOptions {
            read_only: live,
            ..EditOptions::default()
        });
    }
    number
}

/// Scrolls `editor` so that `line` is in view, a third of the way down, unless it already is.
pub fn scroll_into_view(editor: &EditorHandle, line: usize) {
    let s = editor.scroll_state().get_untracked();
    let (top, lines) = (s.target_line, s.viewport_lines.max(4.0));
    let line = line as f64;
    if line < top + 1.0 || line > top + lines - 3.0 {
        let to = (line - lines / 3.0).max(0.0).round() as usize;
        editor.command(Command::Scroll(ScrollCmd::ToLine(to)));
    }
}

impl Session {
    /// Shows `file` in the editor with `line` in view.
    pub fn reveal(self, file: FileId, line: usize) {
        self.shown.set(file);
        if let Some(editor) = self.editor_untracked(file) {
            scroll_into_view(&editor, line);
        }
    }
}
