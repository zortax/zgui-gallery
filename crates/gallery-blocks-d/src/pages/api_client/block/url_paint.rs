//! Colouring the URL. zgui-editor has no grammar for a URL with variables in it, so the field
//! colours its own text with `set_highlights` over the theme's `--syntax-*` captures, and puts a
//! chip behind each `{{variable}}` with a background decoration.

use zgui_editor::syntax::LineSpan;
use zgui_editor::{Decoration, EditorHandle};

use super::data::EnvDef;
use super::env::{Lookup, lookup, variables};

/// The capture names, in the order a span's index counts into. A variable that is not set in
/// the environment falls back along the dots to `--syntax-variable` unless the sheet says more.
const CAPTURES: [&str; 6] = [
    "variable",
    "variable.unset",
    "punctuation",
    "property",
    "string",
    "comment",
];

/// The spans of one line of URL text.
pub fn spans(text: &str, env: &EnvDef) -> Vec<LineSpan> {
    let mut out: Vec<LineSpan> = Vec::new();
    let vars = variables(text);
    let inside = |at: usize| vars.iter().any(|(r, _)| r.contains(&at));
    let mut push = |from: usize, to: usize, cap: u16| {
        if to > from {
            out.push((from as u32, to as u32, cap));
        }
    };
    if let Some(scheme) = text.find("://") {
        push(0, scheme + 3, 5);
    }
    if let Some(q) = text.find('?').filter(|q| !inside(*q)) {
        push(q, q + 1, 2);
        let mut at = q + 1;
        for part in text[q + 1..].split('&') {
            let end = at + part.len();
            match part.find('=') {
                Some(eq) => {
                    push(at, at + eq, 3);
                    push(at + eq, at + eq + 1, 2);
                    push(at + eq + 1, end, 4);
                }
                None => push(at, end, 3),
            }
            if end < text.len() {
                push(end, end + 1, 2);
            }
            at = end + 1;
        }
    }
    // Variables last, so they win over the query colours they sit inside.
    out.retain(|(s, e, _)| {
        !vars
            .iter()
            .any(|(r, _)| (*s as usize) < r.end && r.start < *e as usize)
    });
    for (range, name) in &vars {
        let cap = if matches!(lookup(env, name), Lookup::Value(_)) {
            0
        } else {
            1
        };
        out.push((range.start as u32, range.end as u32, cap));
    }
    out.sort_by_key(|s| s.0);
    out
}

/// Colours the field's text and chips its variables for `env`.
pub fn paint_url(editor: &EditorHandle, env: &EnvDef) {
    let text = editor.query(|s| s.rope().to_string());
    let line = text.lines().next().unwrap_or_default();
    // The vocabulary first; then the one line's spans, which also takes away old ones.
    editor.set_highlights(
        CAPTURES.iter().map(|c| (*c).to_owned()).collect(),
        Vec::new(),
    );
    editor.put_highlights(0, vec![spans(line, env).into()]);
    let chips = variables(line)
        .into_iter()
        .map(|(range, name)| match lookup(env, name) {
            Lookup::Value(_) => Decoration::background(range, "apic-var"),
            _ => Decoration::background(range, "apic-var-missing"),
        })
        .collect();
    editor.set_decorations("variables", chips);
}
