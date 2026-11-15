use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::editor::Editor;
use super::format::Format;

/// A number field whose label scrubs: drag the letter sideways to change the value, Shift for
/// ten times the speed. The field follows the scene until it is focused; then what is typed is
/// kept until Enter or leaving it applies it, and Escape puts the value back. The arrow keys
/// step it. With nothing to show it is disabled and reads as a dash.
#[component]
pub fn ScrubField(
    editor: Editor,
    /// The letter beside the value; X, Y and Z take their axis colour.
    letter: &'static str,
    /// What a reader hears it called.
    name: &'static str,
    read: fn(Editor) -> Option<f64>,
    write: fn(Editor, f64),
    /// The undo step's name, `{}` standing for the selected object's; `None` for a value
    /// undo leaves alone, such as the camera's.
    #[prop(optional)]
    undo: Option<&'static str>,
    format: Format,
    /// How far one pixel of scrubbing moves the value.
    #[prop(default = 0.01)]
    per_px: f64,
) -> impl IntoView {
    let value = Memo::new(move |_| read(editor));
    let off = Signal::derive_local(move || value.get().is_none());
    let draft = RwSignal::new_local(String::new());
    let editing = RwSignal::new_local(false);
    let field = NodeRef::new();
    let show = move || draft.set(format.show(value.get_untracked()));
    let follow = RenderEffect::new(move |_| {
        let text = format.show(value.get());
        if !editing.get_untracked() {
            draft.set(text);
        }
    });
    on_cleanup_local(move || drop(follow));
    let commit = move || {
        if let Some(label) = undo {
            editor.commit(label.replace("{}", &editor.selected_name()));
        }
    };
    let apply = move || {
        if let Some(v) = format.parse(&draft.get_untracked()).map(|v| format.keep(v))
            && value.get_untracked() != Some(v)
        {
            write(editor, v);
            commit();
        }
        show();
    };
    let nudge = move |by: f64| {
        if let Some(v) = value.get_untracked() {
            write(editor, format.keep(v + by));
            commit();
            show();
            field.select_all();
        }
    };

    // Where a scrub started, and the value then.
    let grab = StoredValue::new_local(None::<(f32, f64)>);
    let scrubbing = RwSignal::new_local(false);
    let flag = |on: bool| on.then(|| "true".to_owned());

    view! {
        row(class = "sv-field", attr:data-off = move || flag(off.get())) {
            control(
                class = "sv-field__scrub",
                // The field beside it takes the keys; the letter is for the pointer.
                tabindex = Focus::Programmatic,
                attr:data-axis = letter.to_lowercase(),
                attr:data-scrubbing = move || flag(scrubbing.get()),
                a11y:hidden = true,
                on:pointer_down = move |ev| {
                    let Some(start) = value.get_untracked() else { return };
                    if ev.button == Some(PointerButton::Primary) {
                        ev.capture_pointer();
                        grab.set_value(Some((ev.position.x.0, start)));
                        scrubbing.set(true);
                    }
                },
                on:pointer_move = move |ev| {
                    let Some((x0, start)) = grab.get_value() else { return };
                    let fast = if ev.modifiers.shift() { 10.0 } else { 1.0 };
                    let moved = f64::from(ev.position.x.0 - x0) * per_px * fast;
                    write(editor, format.keep(start + moved));
                },
                on:pointer_up = move |ev| {
                    if grab.get_value().is_some() {
                        ev.release_pointer();
                        grab.set_value(None);
                        scrubbing.set(false);
                        commit();
                    }
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    grab.set_value(None);
                    scrubbing.set(false);
                }
            ) {
                text {{letter}}
            }
            Input(
                node_ref = field,
                value = draft,
                label = name,
                disabled = off,
                class = "sv-field__input",
                on:focus_in = move |_| {
                    editing.set(true);
                    field.select_all();
                },
                on:focus_out = move |_| {
                    apply();
                    editing.set(false);
                },
                on:key_down = move |ev| {
                    let by = format.step * if ev.modifiers.shift() { 10.0 } else { 1.0 };
                    match &ev.key {
                        Key::Named(NamedKey::Enter) => {
                            apply();
                            field.select_all();
                        }
                        Key::Named(NamedKey::Escape) => {
                            show();
                            field.select_all();
                        }
                        Key::Named(NamedKey::ArrowUp) => nudge(by),
                        Key::Named(NamedKey::ArrowDown) => nudge(-by),
                        _ => return,
                    }
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            )
        }
    }
}
