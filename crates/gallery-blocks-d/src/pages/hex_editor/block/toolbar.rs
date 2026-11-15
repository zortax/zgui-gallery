use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{FILE_NAME, FILE_PATH};
use super::decode::grouped;
use super::doc::HexDoc;
use super::find_field::FindFieldProps;

/// The file, undo and redo, go-to, find, and the view switches.
///
/// Buttons that cannot act are disabled rather than hidden, so the bar never reflows.
#[component]
pub fn Toolbar(doc: HexDoc) -> impl IntoView {
    let dirty = move || (doc.modified_count() > 0).then(|| "true".to_owned());

    view! {
        row(class = "hexed-toolbar") {
            row(class = "hexed-file") {
                box(class = "hexed-file__icon") { Lucide(icon = lucide::FILE_IMAGE) }
                column(class = "hexed-file__text") {
                    row(class = "hexed-file__title") {
                        text(class = "hexed-file__name") {{FILE_NAME}}
                        // Always there and faded in, so the name never moves when it appears.
                        box(class = "hexed-file__dirty", attr:data-on = dirty, a11y:label = "Unsaved changes")
                    }
                    text(class = "hexed-file__path") {{format!("{} B · {FILE_PATH}", grouped(doc.len()))}}
                }
            }
            Separator(orientation = SeparatorOrientation::Vertical, class = "hexed-toolbar__rule")
            ButtonGroup {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    class = "hexed-undo",
                    disabled = Signal::derive_local(move || !doc.can_undo()),
                    a11y:label = "Undo",
                    on:click = move |_| doc.undo()
                ) {
                    Lucide(icon = lucide::UNDO_2)
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    class = "hexed-redo",
                    disabled = Signal::derive_local(move || !doc.can_redo()),
                    a11y:label = "Redo",
                    on:click = move |_| doc.redo()
                ) {
                    Lucide(icon = lucide::REDO_2)
                }
            }
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        class = "hexed-goto",
                        on:click = move |_| doc.goto_open.set(true)
                    ) {
                        Lucide(icon = lucide::ARROW_RIGHT_TO_LINE)
                        "Go to"
                    }
                }
                TooltipContent {
                    row(class = "hexed-tip") {
                        text {"Go to offset"}
                        KbdGroup { Kbd {"Ctrl"} Kbd {"G"} }
                    }
                }
            }
            FindField(doc = doc)
            spacer()
            label(class = "hexed-switch") {
                Switch(checked = doc.bands, size = SwitchSize::Sm, class = "hexed-switch__control")
                text {"Bands"}
            }
            Tooltip {
                TooltipTrigger {
                    Toggle(
                        pressed = doc.read_only,
                        variant = ToggleVariant::Outline,
                        size = ToggleSize::Sm,
                        label = "Read-only",
                        class = "hexed-lock"
                    ) {
                        Lucide(icon = lucide::LOCK)
                    }
                }
                TooltipContent {"Read-only"}
            }
        }
    }
}
