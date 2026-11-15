use gallery_kit::code::languages;
use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_editor::{
    Decoration, EditorConfig, EditorEvent, EditorHandle, EditorProps, GutterMode, KeyFilter,
    UnderlineStyle,
};
use zgui_ui::prelude::*;

use super::json::{JsonError, parse};
use super::request::Request;
use super::response::bytes;
use super::workspace::Workspace;

/// The body, as JSON in an editor with the JSON grammar.
///
/// Every edit is read again: an error is marked where it is with a squiggle and named on the
/// line under the editor, which is always there, so the editor never changes height. Beautify
/// rewrites the body indented, as one edit that Ctrl+Z takes back, and is disabled while the
/// body is not JSON. A method without a body keeps the editor, with a note floating over it.
#[component]
pub fn BodyPanel(ws: Workspace, request: Request) -> impl IntoView {
    let problem = RwSignal::new_local(None::<JsonError>);
    let check = move |editor: &EditorHandle| {
        let text = request.body_text();
        let found = if text.trim().is_empty() {
            None
        } else {
            parse(&text).err()
        };
        match &found {
            Some(e) => {
                // The character the reader stopped at, or the last one at the end of the text.
                let (start, c) = text
                    .char_indices()
                    .take_while(|(i, _)| *i <= e.at)
                    .last()
                    .unwrap_or((0, ' '));
                let squiggle = Decoration::underline(
                    start..start + c.len_utf8(),
                    UnderlineStyle::Squiggly,
                    "apic-error",
                );
                editor.set_decorations("problem", vec![squiggle]);
            }
            None => editor.clear_decorations("problem"),
        }
        problem.set(found);
    };
    let on_key: KeyFilter = Box::new(move |event, modifiers, _| {
        let letter = |c: &str| matches!(&event.key_without_modifiers, Key::Character(k) if k.eq_ignore_ascii_case(c));
        match (modifiers.control(), &event.key) {
            (true, Key::Named(NamedKey::Enter)) => ws.send(request.id),
            (true, _) if letter("s") => ws.save(),
            _ => return false,
        }
        true
    });
    let on_event = move |event: EditorEvent| {
        if matches!(event, EditorEvent::Edited { .. }) {
            request.body_edits.update(|n| *n += 1);
            if let Some(editor) = request.body_editor.get_value() {
                check(&editor);
            }
        }
    };
    let on_ready = move |editor: EditorHandle| {
        check(&editor);
        request.body_editor.set_value(Some(editor));
    };
    on_cleanup_local(move || request.body_editor.set_value(None));
    let config = EditorConfig {
        gutter: GutterMode::Absolute,
        scrolloff: 2,
        ..EditorConfig::default()
    };

    let empty = move || {
        request.body_edits.get();
        request.body_text().trim().is_empty()
    };
    let invalid = Signal::derive_local(move || empty() || problem.with(Option::is_some));
    let beautify = move |_: &mut EventCx<'_, events::Click>| {
        if let Ok(value) = parse(&request.body_text()) {
            request.set_body(&value.pretty());
        }
    };
    let size = move || {
        request.body_edits.get();
        bytes(request.body_text().len())
    };
    let message = move || {
        problem.with(|p| match p {
            Some(e) => format!("Line {}, column {}: {}", e.line, e.col, e.message),
            None => String::new(),
        })
    };
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let bodiless = move || on(!request.method.get().has_body());

    view! {
        column(class = "apic-body", attr:data-bodiless = bodiless) {
            row(class = "apic-body__bar") {
                text(class = "apic-body__type") {"JSON"}
                text(class = "apic-body__size") {{size}}
                spacer()
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "apic-beautify",
                    disabled = invalid,
                    a11y:label = "Beautify the body",
                    on:click = beautify
                ) {
                    Lucide(icon = lucide::WAND_SPARKLES)
                    "Beautify"
                }
            }
            stack(class = "apic-body__host") {
                Editor(
                    class = "apic-code apic-body__editor",
                    document = request.body.get_value(),
                    config = config,
                    language = "json",
                    registry = languages(),
                    autofocus = false,
                    on_key = on_key,
                    on_event = Box::new(on_event) as Box<dyn Fn(EditorEvent)>,
                    on_ready = Box::new(on_ready) as Box<dyn Fn(EditorHandle)>
                )
                box(class = "apic-body__note") {
                    text {{move || format!("{} requests usually have no body. It is not sent.", request.method.get().as_str())}}
                }
            }
            row(class = "apic-hint", attr:data-on = move || on(problem.with(Option::is_some)), a11y:role = {Role::Status}) {
                Lucide(icon = lucide::CIRCLE_ALERT)
                text {{message}}
            }
        }
    }
}
