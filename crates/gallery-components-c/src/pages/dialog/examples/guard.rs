use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn DialogGuard() -> impl IntoView {
    let open = RwSignal::new_local(false);
    let confirm = RwSignal::new_local(false);
    let note = RwSignal::new_local(String::new());
    let dirty = move || !note.get_untracked().trim().is_empty();

    // A controlled binding: the dialog asks, this decides. Closing with unsaved text asks for
    // confirmation instead of closing.
    let guarded = Binding::controlled(open, move |next: bool| {
        if !next && dirty() {
            confirm.set(true);
        } else {
            open.set(next);
        }
    });

    view! {
        Dialog(open = guarded) {
            DialogTrigger(variant = ButtonVariant::Outline, class = "dialog-guard-trigger") {
                "Add a note"
            }
            DialogContent {
                DialogHeader {
                    DialogTitle {"Add a note"}
                    DialogDescription {
                        "Type something, then try Escape or a press outside the dialog."
                    }
                }
                Textarea(value = note, placeholder = "Call the supplier about the delay…")
                DialogFooter {
                    DialogClose(variant = ButtonVariant::Outline) {"Cancel"}
                    Button(on:click = move |_| {
                        note.set(String::new());
                        open.set(false);
                    }) {
                        "Save note"
                    }
                }
                AlertDialog(open = confirm) {
                    AlertDialogContent(size = AlertDialogSize::Sm) {
                        AlertDialogHeader {
                            AlertDialogTitle {"Discard this note?"}
                            AlertDialogDescription {"What you typed will be lost."}
                        }
                        AlertDialogFooter {
                            AlertDialogCancel {"Keep editing"}
                            AlertDialogAction(
                                variant = ButtonVariant::Destructive,
                                on:click = move |_| {
                                    note.set(String::new());
                                    open.set(false);
                                }
                            ) {
                                "Discard"
                            }
                        }
                    }
                }
            }
        }
    }
}
