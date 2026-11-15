use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::location;
use super::decode::{grouped, hex_offset, target};
use super::doc::HexDoc;

/// Ctrl+G: jump to an offset.
///
/// The dialog's content is rebuilt each time it opens, so the form inside is its own component
/// and starts empty every time.
#[component]
pub fn GotoDialog(doc: HexDoc) -> impl IntoView {
    view! {
        Dialog(open = doc.goto_open) {
            DialogContent(class = "hexed-goto-dialog") {
                DialogHeader {
                    DialogTitle {"Go to offset"}
                    DialogDescription {
                        "Hex as 0x1F0 or 1F0h, decimal as 496, or +/- to move from the caret."
                    }
                }
                GotoForm(doc = doc)
            }
        }
    }
}

#[component]
fn GotoForm(doc: HexDoc) -> impl IntoView {
    let text = RwSignal::new_local(String::new());
    let len = doc.len();
    let parsed = move || {
        target(&text.get(), doc.cursor.get_untracked()).and_then(|at| {
            if at < len {
                Ok(at)
            } else {
                Err("Past the end of the file")
            }
        })
    };
    // The line under the field is always there: a preview of where Go will land, or why it cannot.
    let hint = move || {
        if text.with(|t| t.trim().is_empty()) {
            return format!(
                "{} bytes, 0x00000000 to 0x{}",
                grouped(len),
                hex_offset(len - 1)
            );
        }
        match parsed() {
            Ok(at) => {
                let place = location(at).map_or(String::new(), |(chunk, field)| {
                    field.map_or(chunk.clone(), |f| format!("{chunk} › {f}"))
                });
                format!("0x{} · {} · {place}", hex_offset(at), grouped(at))
            }
            Err(why) => why.to_owned(),
        }
    };
    let invalid =
        Signal::derive_local(move || !text.with(|t| t.trim().is_empty()) && parsed().is_err());
    let go = move || {
        if let Ok(at) = parsed() {
            doc.place(at, false);
            doc.reveal(true);
            doc.goto_open.set(false);
        }
    };

    view! {
        column(class = "hexed-goto-form") {
            Input(
                value = text,
                placeholder = "0x0000",
                label = "Offset",
                invalid = invalid,
                class = "hexed-goto-form__input",
                on:key_down = move |ev| {
                    if ev.key == Key::Named(NamedKey::Enter) {
                        go();
                        ev.prevent_default();
                    }
                }
            )
            text(
                class = "hexed-goto-form__hint",
                attr:data-invalid = move || invalid.get().then(|| "true".to_owned())
            ) {{move || hint()}}
        }
        DialogFooter {
            DialogClose(variant = ButtonVariant::Outline) {"Cancel"}
            Button(
                class = "hexed-goto-form__go",
                disabled = Signal::derive_local(move || parsed().is_err()),
                on:click = move |_| go()
            ) {
                "Go"
            }
        }
    }
}
