use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::fs_items::FsItemsProps;
use super::partitioner::Partitioner;
use super::reasons::Action;
use super::tool_button::ToolButtonProps;

/// Every operation, always in the same place. A button that does not apply to the selection is
/// disabled, and its tooltip says why: a mounted partition cannot be deleted or resized.
#[component]
pub fn Toolbar(parts: Partitioner) -> impl IntoView {
    let reason = move |action: Action| Signal::derive_local(move || parts.why_not(action));
    let cannot_format = Signal::derive_local(move || parts.why_not(Action::Format).is_some());
    let format_tip = move || {
        parts
            .why_not(Action::Format)
            .unwrap_or_else(|| "Queue a new, empty file system in its place.".to_owned())
    };

    view! {
        row(class = "dpart-toolbar", a11y:role = {Role::Toolbar}, a11y:label = "Operations") {
            ToolButton(
                icon = lucide::SQUARE_PLUS,
                label = "New",
                hint = "Make a partition in the selected free space.",
                reason = reason(Action::New),
                class = "dpart-toolbar__new",
                on:click = move |_| parts.open_new()
            )
            ToolButton(
                icon = lucide::TRASH_2,
                label = "Delete",
                hint = "Queue deleting the selected partition.",
                reason = reason(Action::Delete),
                class = "dpart-toolbar__delete",
                on:click = move |_| parts.queue_delete()
            )
            ToolButton(
                icon = lucide::MOVE_HORIZONTAL,
                label = "Resize/Move",
                hint = "Change where the partition starts and how big it is.",
                reason = reason(Action::Resize),
                class = "dpart-toolbar__resize",
                on:click = move |_| parts.open_resize()
            )
            Separator(orientation = SeparatorOrientation::Vertical, class = "dpart-toolbar__sep")
            DropdownMenu {
                Tooltip {
                    TooltipTrigger {
                        DropdownMenuTrigger(
                            variant = ButtonVariant::Ghost,
                            size = ButtonSize::Sm,
                            disabled = cannot_format,
                            class = "dpart-toolbar__format"
                        ) {
                            Lucide(icon = lucide::BRUSH_CLEANING, size = IconSize::Sm)
                            "Format as"
                            Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm)
                        }
                    }
                    TooltipContent(class = "dpart-tip") {
                        column(class = "dpart-tip__body") {
                            text(class = "dpart-tip__title") {"Format as"}
                            box(class = "dpart-tip__text") {{format_tip}}
                        }
                    }
                }
                DropdownMenuContent(class = "dpart-menu") { FsItems(parts = parts) }
            }
            ToolButton(
                icon = lucide::TAG,
                label = "Label",
                hint = "Name the file system.",
                reason = reason(Action::Label),
                class = "dpart-toolbar__label",
                on:click = move |_| parts.open_label()
            )
            ToolButton(
                icon = lucide::SHIELD_CHECK,
                label = "Check",
                hint = "Queue a check and repair of the file system.",
                reason = reason(Action::Check),
                class = "dpart-toolbar__check",
                on:click = move |_| parts.queue_check()
            )
        }
    }
}
