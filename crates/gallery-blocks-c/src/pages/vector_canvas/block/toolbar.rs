use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::{FILE, PAGE};
use super::studio::Studio;
use super::tool_button::ToolButtonProps;
use super::tool_picker::ToolPickerProps;
use super::zoom_menu::ZoomMenuProps;

/// The file's name, the tools, the arrange commands, history and zoom. Every button is always
/// there; the ones that do not apply to the selection are disabled.
#[component]
pub fn Toolbar(studio: Studio) -> impl IntoView {
    let none = move || studio.selection.with(Vec::is_empty);
    view! {
        row(class = "vc-toolbar") {
            row(class = "vc-toolbar__brand") {
                box(class = "vc-toolbar__logo") {
                    Lucide(icon = lucide::PEN_TOOL, size = IconSize::Sm)
                }
                column(class = "vc-toolbar__titles") {
                    text(class = "vc-toolbar__file") {{FILE}}
                    text(class = "vc-toolbar__page") {{format!("Drafts / {PAGE}")}}
                }
            }
            box(class = "vc-toolbar__divider")
            ToolPicker(studio = studio)
            box(class = "vc-toolbar__divider")
            ToolButton(
                icon = lucide::GROUP,
                label = "Group selection",
                keys = "Ctrl+G",
                class = "vc-toolbar__group",
                disabled = Signal::derive_local(move || !studio.can_group()),
                on:click = move |_| studio.group_selected()
            )
            ToolButton(
                icon = lucide::UNGROUP,
                label = "Ungroup",
                keys = "Ctrl+Shift+G",
                class = "vc-toolbar__ungroup",
                disabled = Signal::derive_local(move || !studio.can_ungroup()),
                on:click = move |_| studio.ungroup_selected()
            )
            ToolButton(
                icon = lucide::BRING_TO_FRONT,
                label = "Bring forward",
                keys = "Ctrl+]",
                class = "vc-toolbar__forward",
                disabled = Signal::derive_local(move || !studio.can_restack(true)),
                on:click = move |_| studio.restack(true)
            )
            ToolButton(
                icon = lucide::SEND_TO_BACK,
                label = "Send backward",
                keys = "Ctrl+[",
                class = "vc-toolbar__backward",
                disabled = Signal::derive_local(move || !studio.can_restack(false)),
                on:click = move |_| studio.restack(false)
            )
            ToolButton(
                icon = lucide::COPY,
                label = "Duplicate",
                keys = "Ctrl+D",
                class = "vc-toolbar__duplicate",
                disabled = Signal::derive_local(none),
                on:click = move |_| studio.duplicate_selected()
            )
            ToolButton(
                icon = lucide::TRASH_2,
                label = "Delete",
                keys = "Delete",
                class = "vc-toolbar__delete",
                disabled = Signal::derive_local(none),
                on:click = move |_| studio.delete_selected()
            )
            spacer()
            ToolButton(
                icon = lucide::UNDO_2,
                label = "Undo",
                keys = "Ctrl+Z",
                class = "vc-toolbar__undo",
                disabled = Signal::derive_local(move || !studio.can_undo()),
                on:click = move |_| studio.undo()
            )
            ToolButton(
                icon = lucide::REDO_2,
                label = "Redo",
                keys = "Ctrl+Shift+Z",
                class = "vc-toolbar__redo",
                disabled = Signal::derive_local(move || !studio.can_redo()),
                on:click = move |_| studio.redo()
            )
            box(class = "vc-toolbar__divider")
            ZoomMenu(studio = studio)
        }
    }
}
