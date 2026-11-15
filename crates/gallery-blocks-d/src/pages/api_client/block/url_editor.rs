use zgui::prelude::*;
use zgui::{component, view};
use zgui_editor::{EditorConfig, EditorEvent, EditorHandle, EditorProps, GutterMode, KeyFilter};
use zgui_ui::overlay::HoverIntent;

use super::env::variables;
use super::request::Request;
use super::url_field::Hovered;
use super::url_paint::paint_url;
use super::workspace::Workspace;

/// A one-line editor over the URL. Enter sends, Tab leaves, and a pasted line break is taken
/// out; everything else edits as in any editor, with undo.
#[component]
pub fn UrlEditor(ws: Workspace, request: Request, hovered: Hovered) -> impl IntoView {
    let intent = HoverIntent::current();
    let anchor = intent
        .as_ref()
        .map_or_else(NodeRef::new, |i| i.state().trigger());
    let line = NodeRef::new();
    let env = ws.env;

    let on_key: KeyFilter = Box::new(move |event, modifiers, _| {
        match &event.key {
            Key::Named(NamedKey::Enter) => ws.send(request.id),
            Key::Named(NamedKey::Tab) => {
                let to = if modifiers.shift() {
                    FocusMove::Prev
                } else {
                    FocusMove::Next
                };
                line.focus_move(to);
            }
            Key::Character(k) if modifiers.control() && k.eq_ignore_ascii_case("s") => ws.save(),
            _ => return false,
        }
        true
    });
    let on_event = move |event: EditorEvent| {
        if !matches!(event, EditorEvent::Edited { .. }) {
            return;
        }
        let Some(editor) = request.url_editor.get_value() else {
            return;
        };
        let text = editor.query(|s| s.rope().to_string());
        if text.contains(['\n', '\r']) {
            editor.set_text(&text.replace(['\n', '\r'], ""));
            return;
        }
        paint_url(&editor, env.def_untracked());
        request.url_typed(text);
    };
    let on_ready = move |editor: EditorHandle| {
        paint_url(&editor, env.def_untracked());
        request.url_editor.set_value(Some(editor));
    };
    on_cleanup_local(move || request.url_editor.set_value(None));
    let config = EditorConfig {
        gutter: GutterMode::None,
        scrollbar: false,
        smooth_scroll: false,
        ..EditorConfig::default()
    };

    let enter = intent.clone();
    let leave = intent.clone();
    let place = move |range: &std::ops::Range<usize>| {
        let editor = request.url_editor.get_value()?;
        let from = editor.local_point_for_byte(range.start)?;
        let to = editor.local_point_for_byte(range.end)?;
        Some((from.x, to.x - from.x))
    };
    let left = move || {
        hovered.with(|h| {
            h.as_ref()
                .and_then(|(r, _)| place(r))
                .map(|(x, _)| format!("{x}px"))
        })
    };
    let width = move || {
        hovered.with(|h| {
            h.as_ref()
                .and_then(|(r, _)| place(r))
                .map(|(_, w)| format!("{w}px"))
        })
    };

    view! {
        box(
            node_ref = line,
            class = "apic-url",
            on:pointer_move = move |ev| {
                let Some(editor) = request.url_editor.get_value() else { return };
                let text = request.url.get_untracked();
                let hit = editor
                    .byte_for_point(ev.position.x.0, ev.position.y.0)
                    .and_then(|byte| {
                        variables(&text)
                            .into_iter()
                            .find(|(r, _)| r.start <= byte && byte < r.end)
                            .map(|(r, name)| (r, name.to_owned()))
                    });
                match hit {
                    Some(hit) => {
                        if hovered.with_untracked(|h| h.as_ref() != Some(&hit)) {
                            hovered.set(Some(hit));
                        }
                        if let Some(intent) = &enter { intent.enter() }
                    }
                    None => {
                        if let Some(intent) = &enter { intent.leave() }
                    }
                }
            },
            on:pointer_leave = move |_| { if let Some(intent) = &leave { intent.leave() } }
        ) {
            Editor(
                class = "apic-url__editor",
                document = zgui_editor::Document::new(&request.url.get_untracked()),
                config = config,
                autofocus = false,
                on_key = on_key,
                on_event = Box::new(on_event) as Box<dyn Fn(EditorEvent)>,
                on_ready = Box::new(on_ready) as Box<dyn Fn(EditorHandle)>,
                a11y:label = "URL"
            )
            box(
                node_ref = anchor,
                class = "apic-url__anchor",
                style:left = left,
                style:width = width,
                a11y:hidden = true
            )
        }
    }
}
