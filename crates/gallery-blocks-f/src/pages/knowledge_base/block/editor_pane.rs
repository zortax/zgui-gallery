use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::kb::Kb;
use super::note_editor::NoteEditorProps;
use super::preview::PreviewProps;

/// The note in front: where it is and whether it is saved, the editor, and the live preview
/// beside it.
///
/// The editor and the preview are two columns of one grid. Hiding the preview takes its column
/// to nothing with a transition while it fades, so the editor widens smoothly instead of
/// jumping. Typing changes neither column: the preview scrolls inside its own.
#[component]
pub fn EditorPane(kb: Kb, active: Signal<bool, LocalStorage>) -> impl IntoView {
    let flag = |on: bool| on.then(|| "true".to_owned());
    let folder = move || {
        kb.active
            .get()
            .and_then(|id| kb.location(id))
            .unwrap_or_else(|| "Workshop".to_owned())
    };
    let title = move || kb.active.get().map(|id| kb.title(id)).unwrap_or_default();
    let split = Binding::controlled(
        Signal::derive_local(move || kb.split.get()),
        move |on: bool| kb.split.set(on),
    );
    let empty = move || kb.active.get().is_none();

    view! {
        column(class = "kb-editor-pane", attr:data-active = move || flag(active.get())) {
            row(class = "kb-note-head") {
                row(class = "kb-crumbs", attr:data-empty = move || flag(empty())) {
                    text(class = "kb-crumbs__folder") {{folder}}
                    Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm, class = "kb-crumbs__sep")
                    text(class = "kb-crumbs__title") {{title}}
                }
                // "Saved" and "Saving…" share one slot as wide as the wider of the two.
                box(class = "kb-saved", attr:data-saved = move || flag(kb.saved.get())) {
                    row(class = "kb-saved__done") {
                        Lucide(icon = lucide::CLOUD_CHECK, size = IconSize::Sm)
                        text {"Saved"}
                    }
                    row(class = "kb-saved__busy") {
                        box(class = "kb-saved__dot")
                        text {"Saving…"}
                    }
                }
                Tooltip {
                    TooltipTrigger {
                        Toggle(
                            pressed = split,
                            size = ToggleSize::Sm,
                            variant = ToggleVariant::Outline,
                            label = "Show preview",
                            class = "kb-split-toggle"
                        ) {
                            Lucide(icon = lucide::COLUMNS_2, size = IconSize::Sm)
                            "Preview"
                        }
                    }
                    TooltipContent {"Live preview  Ctrl+E"}
                }
            }
            // With no note open, the empty state takes the editor's and the preview's place in
            // the same cell; the head above keeps its buttons.
            stack(class = "kb-note-body") {
                box(class = "kb-split", attr:data-split = move || flag(kb.split.get())) {
                    box(class = "kb-split__editor") {
                        NoteEditor(kb = kb)
                    }
                    box(class = "kb-split__preview") {
                        Preview(kb = kb)
                    }
                }
                column(class = "kb-empty", attr:data-shown = move || flag(empty())) {
                    Lucide(icon = lucide::NOTEBOOK_PEN, size = IconSize::Lg)
                    text(class = "kb-empty__title") {"No note is open"}
                    text(class = "kb-empty__hint") {"Pick one in the vault, or press Ctrl+P to find one."}
                }
            }
        }
    }
}
