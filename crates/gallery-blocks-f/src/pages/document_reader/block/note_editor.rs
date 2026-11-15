use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::OverlayState;
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::annotation::Mark;
use super::reader::Reader;

/// The editor of the open note, in a popover beside its pin.
///
/// The popover is opened by the reader, not by a trigger of its own, so it is built from the
/// parts a `Popover` is made of: an `OverlayState` that `editing` drives, anchored to the box laid
/// over the open note's pin, and the `PopoverContent` that finds it.
#[component]
pub fn NoteEditor(reader: Reader) -> impl IntoView {
    let open = Binding::controlled(
        Signal::derive_local(move || reader.editing.get().is_some()),
        move |open: bool| {
            if !open {
                reader.close_editor();
            }
        },
    );
    OverlayState::new(open, false, None)
        .anchored_to(reader.note_anchor)
        .provide();
    // While it fades out, the surface keeps the note it was showing.
    let last = StoredValue::new_local(None::<u32>);
    let shown = move || {
        let id = reader.editing.get().or_else(|| last.get_value());
        last.set_value(id);
        id.into_iter().collect::<Vec<_>>()
    };
    view! {
        PopoverContent(
            placement = Placement::new(Side::Right, Align::Start),
            offset = 6.0,
            class = "reader-note-editor"
        ) {
            for id in move || shown(), key = |id: &u32| *id {
                NoteForm(reader = reader, id = id)
            }
        }
    }
}

#[component]
fn NoteForm(reader: Reader, id: u32) -> impl IntoView {
    let body = Binding::controlled(
        Signal::derive_local(move || match reader.annotation(id).map(|a| a.mark) {
            Some(Mark::Note { body, .. }) => body,
            _ => String::new(),
        }),
        move |text: String| reader.set_note_body(id, text),
    );
    let byline = move || {
        reader
            .annotation(id)
            .map(|a| format!("{} · {} · page {}", a.author, a.when, a.page + 1))
            .unwrap_or_default()
    };
    // The text box takes the focus once it is there, so a new note can be typed straight away.
    let field = NodeRef::new();
    let focus = RenderEffect::new(move |_| {
        if field.get().is_some() {
            field.focus();
        }
    });
    on_cleanup_local(move || drop(focus));

    view! {
        column(class = "reader-note-form") {
            row(class = "reader-note-form__head") {
                Lucide(icon = lucide::STICKY_NOTE, size = IconSize::Sm)
                text(class = "reader-note-form__by") {{byline}}
            }
            Textarea(
                node_ref = field,
                value = body,
                placeholder = "Write a note…",
                label = "Note",
                class = "reader-note-form__text"
            )
            row(class = "reader-note-form__foot") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "reader-note-form__delete",
                    on:click = move |_| reader.delete_annotation(id)
                ) {
                    Lucide(icon = lucide::TRASH_2, size = IconSize::Sm)
                    "Delete"
                }
                spacer()
                Button(size = ButtonSize::Sm, on:click = move |_| reader.close_editor()) {"Done"}
            }
        }
    }
}
