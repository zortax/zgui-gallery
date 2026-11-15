use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::FILE_NAME;
use super::ink_menu::InkMenuProps;
use super::page_nav::PageNavProps;
use super::reader::{Reader, Tool};
use super::tool_button::{ToolButtonProps, ToolToggleProps};
use super::zoom_menu::ZoomMenuProps;

/// The reader's toolbar, in three parts: the sidebar, the tools and the file's name on the
/// left, the page in the middle, and zoom, rotation, find and presenting on the right. The
/// middle part is centred whatever the outer two hold, and every control keeps its place: those
/// that do not apply are disabled, and every changing value has a slot of its own.
#[component]
pub fn Toolbar(reader: Reader) -> impl IntoView {
    let sidebar = Binding::controlled(
        Signal::derive_local(move || reader.sidebar.get()),
        move |on: bool| reader.sidebar.set(on),
    );
    let tool = Binding::controlled(
        Signal::derive_local(move || vec![reader.tool.get().key().to_owned()]),
        // Pressing the tool that is on gives the hand back.
        move |value: Vec<String>| {
            let key = value.first().map_or("hand", String::as_str);
            reader.tool.set(Tool::from_key(key));
        },
    );
    let press = |run: fn(Reader)| UnsyncCallback::new(move |()| run(reader));

    view! {
        box(class = "reader-toolbar", a11y:role = {Role::Toolbar}, a11y:label = "Document") {
            row(class = "reader-toolbar__start") {
                ToolToggle(icon = lucide::PANEL_LEFT, label = "Sidebar", keys = "F9", pressed = sidebar)
                Separator(orientation = SeparatorOrientation::Vertical, class = "reader-toolbar__rule")
                ToggleGroup(value = tool, size = ToggleSize::Sm, label = "Tool", class = "reader-tools") {
                    ToolItem(tool = Tool::Hand, icon = lucide::HAND, label = "Hand")
                    ToolItem(tool = Tool::Highlight, icon = lucide::HIGHLIGHTER, label = "Highlight")
                    ToolItem(tool = Tool::Note, icon = lucide::STICKY_NOTE, label = "Note")
                }
                InkMenu(reader = reader)
                Separator(orientation = SeparatorOrientation::Vertical, class = "reader-toolbar__rule")
                row(class = "reader-toolbar__file") {
                    Lucide(icon = lucide::FILE_TEXT, size = IconSize::Sm)
                    box(class = "reader-toolbar__name") {{FILE_NAME}}
                }
            }
            PageNav(reader = reader)
            row(class = "reader-toolbar__end") {
                ToolButton(
                    icon = lucide::ZOOM_OUT,
                    label = "Zoom out",
                    keys = "Ctrl+−",
                    disabled = Signal::derive_local(move || !reader.can_zoom(false)),
                    on_press = UnsyncCallback::new(move |()| reader.zoom_step(false))
                )
                ZoomMenu(reader = reader)
                ToolButton(
                    icon = lucide::ZOOM_IN,
                    label = "Zoom in",
                    keys = "Ctrl+=",
                    disabled = Signal::derive_local(move || !reader.can_zoom(true)),
                    on_press = UnsyncCallback::new(move |()| reader.zoom_step(true))
                )
                ToolButton(
                    icon = lucide::ROTATE_CW,
                    label = "Rotate clockwise",
                    keys = "Ctrl+R",
                    on_press = UnsyncCallback::new(move |()| reader.rotate(true))
                )
                Separator(orientation = SeparatorOrientation::Vertical, class = "reader-toolbar__rule")
                ToolButton(icon = lucide::SEARCH, label = "Find", keys = "Ctrl+F", on_press = press(Reader::open_search))
                ToolButton(icon = lucide::PRESENTATION, label = "Present", keys = "F5", on_press = press(Reader::present))
            }
        }
    }
}

#[component]
fn ToolItem(tool: Tool, icon: &'static str, label: &'static str) -> impl IntoView {
    view! {
        Tooltip {
            TooltipTrigger {
                ToggleGroupItem(value = tool.key(), label = label) {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
            }
            TooltipContent {{label}}
        }
    }
}
