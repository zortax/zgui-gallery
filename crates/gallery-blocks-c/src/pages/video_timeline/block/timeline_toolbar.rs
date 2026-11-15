use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::editor::Editor;
use super::kinds::Tool;
use super::tool_button::ToolButtonProps;
use super::view::View;

/// The timeline's own bar: the tools, snapping and linked selection, the edit commands and the
/// zoom.
#[component]
pub fn TimelineToolbar(editor: Editor) -> impl IntoView {
    let tool = Binding::controlled(
        Signal::derive_local(move || {
            let name = match editor.tool.get() {
                Tool::Select => "select",
                Tool::Razor => "razor",
            };
            vec![name.to_owned()]
        }),
        move |value: Vec<String>| match value.first().map(String::as_str) {
            Some("select") => editor.set_tool(Tool::Select),
            Some("razor") => editor.set_tool(Tool::Razor),
            _ => {}
        },
    );
    let nothing = Signal::derive_local(move || editor.selected.get().is_none());
    let hint = move || match editor.tool.get() {
        Tool::Select => "Drag a clip to move it, or its ends to trim",
        Tool::Razor => "Click a clip to cut it, and its sound with it",
    };
    let zoom = Binding::controlled(
        Signal::derive_local(move || editor.view.with(View::slider)),
        move |value: f64| editor.zoom_to(View::ppf_at(value), None),
    );

    view! {
        row(class = "vt-tl-bar") {
            ToggleGroup(value = tool, size = ToggleSize::Sm, label = "Tool", class = "vt-tl-bar__tools") {
                ToggleGroupItem(value = "select", label = "Selection, A") {
                    Lucide(icon = lucide::MOUSE_POINTER_2, size = IconSize::Sm)
                }
                ToggleGroupItem(value = "razor", label = "Razor, B", class = "vt-tl-bar__razor") {
                    Lucide(icon = lucide::SCISSORS, size = IconSize::Sm)
                }
            }
            Toggle(
                pressed = editor.snapping,
                size = ToggleSize::Sm,
                label = "Snapping, N",
                class = "vt-tl-bar__snap"
            ) {
                Lucide(icon = lucide::MAGNET, size = IconSize::Sm)
            }
            Toggle(
                pressed = editor.linked,
                size = ToggleSize::Sm,
                label = "Linked selection",
                class = "vt-tl-bar__link"
            ) {
                Lucide(icon = lucide::LINK, size = IconSize::Sm)
            }
            box(class = "vt-tl-bar__divider")
            ToolButton(
                icon = lucide::SQUARE_SPLIT_HORIZONTAL,
                label = "Split at the playhead",
                keys = "Ctrl+B",
                class = "vt-tl-bar__split",
                on:click = move |_| editor.split_at_playhead()
            )
            ToolButton(
                icon = lucide::TRASH_2,
                label = "Delete, leaving a gap",
                keys = "Delete",
                class = "vt-tl-bar__delete",
                disabled = nothing,
                on:click = move |_| editor.delete_selected(false)
            )
            ToolButton(
                icon = lucide::BETWEEN_HORIZONTAL_START,
                label = "Ripple delete, closing the gap",
                keys = "Shift+Delete",
                class = "vt-tl-bar__ripple",
                disabled = nothing,
                on:click = move |_| editor.delete_selected(true)
            )
            // What a press does with the tool in hand; it takes the room left and ellipsizes.
            text(class = "vt-tl-bar__hint") {{move || hint()}}
            ToolButton(
                icon = lucide::ZOOM_OUT,
                label = "Zoom out",
                keys = "Ctrl+−",
                class = "vt-tl-bar__zoom-out",
                on:click = move |_| editor.zoom_by(1.0 / 1.5, None)
            )
            Slider(value = zoom, min = 0.0, max = 100.0, step = 0.5, label = "Zoom", class = "vt-tl-bar__zoom")
            ToolButton(
                icon = lucide::ZOOM_IN,
                label = "Zoom in",
                keys = "Ctrl+=",
                class = "vt-tl-bar__zoom-in",
                on:click = move |_| editor.zoom_by(1.5, None)
            )
            ToolButton(
                icon = lucide::FOLD_HORIZONTAL,
                label = "Zoom to fit",
                keys = "Shift+Z",
                class = "vt-tl-bar__fit",
                on:click = move |_| editor.fit()
            )
        }
    }
}
