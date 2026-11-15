use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{FORMAT, PROJECT, TIMELINE};
use super::editor::Editor;
use super::timecode;
use super::tool_button::ToolButtonProps;

/// The window's top bar: the project and timeline, undo and redo, and export.
#[component]
pub fn AppBar(editor: Editor) -> impl IntoView {
    let export = move |_: &mut EventCx<'_, events::Click>| {
        let length = timecode::span(editor.duration.get_untracked());
        editor.toast(
            "Added to the render queue",
            format!("{PROJECT} · {TIMELINE}.mov · {length}"),
        );
    };
    view! {
        row(class = "vt-bar") {
            row(class = "vt-bar__brand") {
                box(class = "vt-bar__logo") {
                    Lucide(icon = lucide::CLAPPERBOARD, size = IconSize::Sm)
                }
                column(class = "vt-bar__titles") {
                    text(class = "vt-bar__project") {{PROJECT}}
                    text(class = "vt-bar__meta") {{format!("{TIMELINE} · {FORMAT}")}}
                }
            }
            spacer()
            ToolButton(
                icon = lucide::UNDO_2,
                label = "Undo",
                keys = "Ctrl+Z",
                class = "vt-bar__undo",
                disabled = Signal::derive_local(move || editor.steps.get().0 == 0),
                on:click = move |_| editor.undo()
            )
            ToolButton(
                icon = lucide::REDO_2,
                label = "Redo",
                keys = "Ctrl+Shift+Z",
                class = "vt-bar__redo",
                disabled = Signal::derive_local(move || editor.steps.get().1 == 0),
                on:click = move |_| editor.redo()
            )
            box(class = "vt-bar__divider")
            Button(size = ButtonSize::Sm, class = "vt-bar__export", on:click = export) {
                Lucide(icon = lucide::UPLOAD, size = IconSize::Sm)
                "Export"
            }
        }
    }
}
