use std::rc::Rc;

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_editor::{Command, EditorHandle, EditorProps, GutterMark, ScrollCmd};

use super::pretty::{CAPTURES, Printed, print};
use super::raw_view::read_only;
use super::response::Response;
use super::viewer::Viewer;

/// The body, indented, in a read-only editor whose gutter folds objects and arrays.
///
/// zgui-editor has no folding, so the text is a projection: a folded container is printed on
/// one line as a summary, and the view is given the new text. The printer colours what it
/// prints, and each line that opens a container gets a gutter mark; a press in the gutter of
/// such a line, or on a folded summary, folds or unfolds it.
#[component]
pub fn PrettyView(viewer: Viewer) -> impl IntoView {
    let editor = StoredValue::new_local(None::<EditorHandle>);
    // What the view shows now, kept for the presses that fold it.
    let printed = StoredValue::new_local(None::<Rc<Printed>>);
    let current = move || {
        let json = viewer.json.get();
        viewer
            .folded
            .with(|folded| json.map(|j| Rc::new(print(&j, folded))))
    };
    // A new response starts unfolded.
    let reset = RenderEffect::new(move |_| {
        viewer.response.with(|_| ());
        viewer.folded.set(Default::default());
    });
    // A fold keeps the view where it is; a new response starts at the top.
    let show = move |editor: &EditorHandle, printed: Option<Rc<Printed>>, keep: bool| {
        let Some(printed) = printed else {
            editor.set_text("");
            editor.clear_gutter_marks("folds");
            return;
        };
        let at = editor.scroll_state().get_untracked();
        editor.set_text(&printed.text);
        if keep {
            editor.command(Command::Scroll(ScrollCmd::ToExact {
                line: at.target_line,
                x_px: at.x_px,
            }));
        }
        let lines = printed.lines.iter().map(|l| l.clone().into()).collect();
        editor.set_highlights(CAPTURES.iter().map(|c| (*c).to_owned()).collect(), lines);
        let marks = printed
            .folds
            .iter()
            .map(|f| GutterMark::new(f.line, if f.folded { "▸" } else { "▾" }, "apic-fold"))
            .collect();
        editor.set_gutter_marks("folds", marks);
    };
    let paint = RenderEffect::new(move |last: Option<Option<Rc<Response>>>| {
        let now = current();
        printed.set_value(now.clone());
        let response = viewer.response.get_untracked();
        let same = matches!((&last, &response), (Some(Some(a)), Some(b)) if Rc::ptr_eq(a, b));
        if let Some(editor) = editor.get_value() {
            show(&editor, now, same);
        }
        response
    });
    on_cleanup_local(move || {
        drop(reset);
        drop(paint);
    });
    let on_ready = move |handle: EditorHandle| {
        show(&handle, printed.get_value(), false);
        editor.set_value(Some(handle));
    };

    // A press in the gutter of a line that opens a container, or on a folded summary.
    let press = move |ev: &mut EventCx<'_, events::PointerDown>| {
        if ev.button != Some(PointerButton::Primary) {
            return;
        }
        let (Some(editor), Some(printed)) = (editor.get_value(), printed.get_value()) else {
            return;
        };
        let (x, y) = (ev.position.x.0, ev.position.y.0);
        let Some(byte) = editor.byte_for_point(x, y) else {
            return;
        };
        let line = editor.query(|s| s.line_col(byte).line);
        let Some(fold) = printed.folds.iter().find(|f| f.line == line) else {
            return;
        };
        let start = editor.query(|s| s.rope().line_to_byte(line));
        let in_gutter = editor.point_for_byte(start).is_some_and(|p| x < p.x - 2.0);
        let on_summary = fold.folded && byte >= start + fold.col;
        if in_gutter || on_summary {
            viewer.toggle_fold(fold.node);
            ev.prevent_default();
        }
    };

    view! {
        box(class = "apic-rbody__host", on:pointer_down = press) {
            Editor(
                class = "apic-code apic-pretty",
                config = read_only(),
                autofocus = false,
                on_ready = Box::new(on_ready) as Box<dyn Fn(EditorHandle)>,
                a11y:label = "Response body"
            )
        }
    }
}
