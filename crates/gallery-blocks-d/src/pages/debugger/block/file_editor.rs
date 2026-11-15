use gallery_kit::code::languages;
use std::rc::Rc;
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use zgui_editor::{
    EditOptions, EditorConfig, EditorHandle, EditorProps, GutterLabel, GutterMode, GutterSource,
    KeyFilter, Paint,
};
use zgui_ui::prelude::*;

use super::condition_popover::ConditionPopoverProps;
use super::decorate::{decorate, scroll_into_view};
use super::gutter_menu::GutterMenuProps;
use super::keys::debug_key;
use super::session::{MenuTarget, Session};
use super::sources::FileId;

/// One file of the program in a read-only editor.
///
/// The editor has no gutter-click event, so a press is taken on the way up through the box
/// around it: `byte_for_point` names the line under the pointer, and a press left of where that
/// line's text starts is in the gutter. A primary press there toggles a breakpoint; a secondary
/// press anywhere records what it landed on for the context menu.
#[component]
pub fn FileEditor(session: Session, file: FileId) -> impl IntoView {
    let handle = RwSignal::new_local(None::<EditorHandle>);
    let document = session.docs.with_value(|docs| docs[file.index()].clone());

    // The line the program stands on, whose number takes the arrow's colour.
    let current = StoredValue::new_local(None::<(usize, &'static str)>);
    let painted = RenderEffect::new(move |_| {
        if let Some(editor) = handle.get() {
            current.set_value(decorate(session, file, &editor));
        }
    });
    // Each pause brings the line it stopped on into view, and so does selecting a frame.
    let followed = RenderEffect::new(move |_| {
        let Some(editor) = handle.get() else { return };
        session.moves.track();
        let frame = session.selected_frame();
        if session.paused()
            && let Some((f, line)) = frame.and_then(|f| f.at)
            && f == file
        {
            scroll_into_view(&editor, line);
        }
    });
    on_cleanup_local(move || {
        drop(painted);
        drop(followed);
    });

    // The numbers are the gutter's own, from a source of ours: it leaves two cells free on the
    // left for a breakpoint and the arrow, and colours the current line's number.
    let numbers = GutterSource {
        paints: ["dbg-arrow", "dbg-exception-arrow", "dbg-frame-arrow"]
            .into_iter()
            .map(Paint::from)
            .collect(),
        label: Rc::new(move |line| {
            let paint = current
                .get_value()
                .filter(|(at, _)| *at == line)
                .map(|(_, paint)| Paint::from(paint));
            Some(GutterLabel {
                text: (line + 1).to_string().into(),
                paint,
            })
        }),
    };
    let on_ready = move |editor: EditorHandle| {
        editor.set_gutter_source(Some(numbers.clone()));
        session
            .editors
            .update(|e| e[file.index()] = Some(editor.clone()));
        handle.set(Some(editor));
    };
    let on_key: KeyFilter =
        Box::new(move |event, modifiers, _| debug_key(session, &event.key, modifiers));
    let config = EditorConfig {
        gutter: GutterMode::Custom { cells: 5 },
        blink: false,
        scrolloff: 3,
        focus_on_secondary: false,
        edit: EditOptions {
            read_only: true,
            ..EditOptions::default()
        },
        ..EditorConfig::default()
    };

    let host = NodeRef::new();
    let press = move |ev: &mut EventCx<'_, events::PointerDown>| {
        let Some(editor) = handle.get_untracked() else {
            return;
        };
        let (x, y) = (ev.position.x.0, ev.position.y.0);
        let Some(byte) = editor.byte_for_point(x, y) else {
            return;
        };
        let (line, start) = editor.query(|s| {
            let line = s.rope().byte_to_line(byte);
            (line, s.rope().line_to_byte(line))
        });
        // The gutter ends where the line's first byte is drawn when the text is not scrolled
        // sideways: where it is drawn, plus the sideways scroll (in device pixels).
        let scrolled = editor.scroll_state().get_untracked().x_px as f32 / host.scale().max(0.001);
        let gutter = editor
            .point_for_byte(start)
            .is_some_and(|at| x < at.x + scrolled - 1.0);
        match ev.button {
            Some(PointerButton::Secondary) => {
                let word = editor.query(|s| s.text_in(s.word_at(byte)));
                let word = (!gutter && word.starts_with(|c: char| c.is_alphabetic() || c == '_'))
                    .then_some(word);
                session.menu.set(Some(MenuTarget {
                    file,
                    line,
                    gutter,
                    word,
                }));
            }
            Some(PointerButton::Primary) if gutter => session.breakpoints.toggle(file, line),
            _ => {}
        }
    };
    let on = |yes: bool| yes.then(|| "true".to_owned());

    view! {
        box(class = "dbg-face dbg-file", attr:data-on = move || on(session.shown.get() == file)) {
            ContextMenu {
                ContextMenuTrigger(class = "dbg-file__area") {
                    box(node_ref = host, class = "dbg-file__host", on:pointer_down = press) {
                        Editor(
                            class = "dbg-code",
                            document = document.clone(),
                            config = config,
                            language = "rust",
                            registry = languages(),
                            autofocus = false,
                            on_key = on_key,
                            on_ready = Box::new(on_ready) as Box<dyn Fn(EditorHandle)>
                        )
                        ConditionPopover(session = session, file = file)
                    }
                }
                ContextMenuContent(class = "dbg-menu") {
                    GutterMenu(session = session)
                }
            }
        }
    }
}
