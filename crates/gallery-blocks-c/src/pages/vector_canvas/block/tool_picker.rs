use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::studio::Studio;
use super::tool::Tool;

/// The tools, one pressed at a time. The group speaks strings and the studio keeps an enum, so
/// the group is controlled, and pressing the active tool leaves it pressed.
#[component]
pub fn ToolPicker(studio: Studio) -> impl IntoView {
    let value = Binding::controlled(
        Signal::derive_local(move || vec![studio.tool.get().key().to_owned()]),
        move |value: Vec<String>| {
            if let Some(tool) = value.first().and_then(|key| Tool::from_key(key)) {
                studio.pick_tool(tool);
            }
        },
    );
    let items = Tool::ALL
        .into_iter()
        .map(|tool| {
            view! {
                Tooltip {
                    TooltipTrigger {
                        ToggleGroupItem(
                            value = tool.key(),
                            label = tool.label(),
                            class = "vc-tools__item"
                        ) {
                            Lucide(icon = tool.icon(), size = IconSize::Sm)
                        }
                    }
                    TooltipContent(class = "vc-tip") {
                        text {{tool.label()}}
                        Kbd {{tool.shortcut().to_string()}}
                    }
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        ToggleGroup(
            value = value,
            size = ToggleSize::Sm,
            spacing = 0.5,
            label = "Tools",
            class = "vc-tools"
        ) {
            {items}
        }
    }
}
