use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::add_menu::AddMenuProps;
use super::camera::View;
use super::data::FILE;
use super::editor::Editor;
use super::tool_button::ToolButtonProps;

/// The window's toolbar: the file, adding and removing objects, undo, and the fixed views.
/// Every button stays where it is and is disabled when it does not apply.
#[component]
pub fn Toolbar(editor: Editor) -> impl IntoView {
    let none = Signal::derive_local(move || editor.selected_id().is_none());
    let no_room = Signal::derive_local(move || editor.selected_id().is_none() || editor.full());
    let no_undo = Signal::derive_local(move || !editor.can_undo());
    let no_redo = Signal::derive_local(move || !editor.can_redo());
    let edited = move || (editor.at.get() > 0).then(|| "true".to_owned());
    let view_button = move |view: View, keys: &'static str| {
        view! {
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::Sm,
                        class = "sv-toolbar__view",
                        on:click = move |_| editor.view(view)
                    ) {{view.label()}}
                }
                TooltipContent(class = "sv-tip") {
                    text {{format!("{} view", view.label())}}
                    Kbd {{keys}}
                }
            }
        }
        .into_view()
    };

    view! {
        row(class = "sv-toolbar") {
            row(class = "sv-toolbar__brand") {
                box(class = "sv-toolbar__logo") {
                    Lucide(icon = lucide::BOX, size = IconSize::Sm)
                }
                column(class = "sv-toolbar__titles") {
                    row(class = "sv-toolbar__file-row") {
                        text(class = "sv-toolbar__file") {{FILE}}
                        // The unsaved-changes dot is always there, and shows once the scene
                        // has changed.
                        box(class = "sv-toolbar__dirty", attr:data-on = edited)
                    }
                    text(class = "sv-toolbar__meta") {"Layout · Scene"}
                }
            }
            box(class = "sv-divider")
            AddMenu(editor = editor)
            ToolButton(
                icon = lucide::COPY,
                class = "sv-toolbar__duplicate",
                label = "Duplicate",
                keys = "Ctrl+D",
                disabled = no_room,
                on:click = move |_| editor.duplicate_selected()
            )
            ToolButton(
                icon = lucide::TRASH_2,
                class = "sv-toolbar__delete",
                label = "Delete",
                keys = "Delete",
                disabled = none,
                on:click = move |_| editor.delete_selected()
            )
            box(class = "sv-divider")
            ToolButton(
                icon = lucide::UNDO_2,
                class = "sv-toolbar__undo",
                label = "Undo",
                keys = "Ctrl+Z",
                disabled = no_undo,
                on:click = move |_| editor.undo()
            )
            ToolButton(
                icon = lucide::REDO_2,
                class = "sv-toolbar__redo",
                label = "Redo",
                keys = "Ctrl+Shift+Z",
                disabled = no_redo,
                on:click = move |_| editor.redo()
            )
            box(class = "sv-spacer")
            row(class = "sv-toolbar__views", a11y:role = {Role::Group}, a11y:label = "Views") {
                {view_button(View::Front, "1")}
                {view_button(View::Right, "3")}
                {view_button(View::Top, "7")}
            }
            ToolButton(
                icon = lucide::SCAN,
                class = "sv-toolbar__frame",
                label = "Frame all",
                keys = "Home",
                on:click = move |_| editor.frame_all()
            )
        }
    }
}
