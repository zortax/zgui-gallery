use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Orientation, Placement, Side};

use super::studio::Studio;
use super::tool::Tool;

/// The tools, one pressed at a time, down the left edge. The group speaks strings and the
/// studio keeps an enum, so the group is controlled, and pressing the active tool leaves it
/// pressed. While Alt is held, the eyedropper shows pressed.
#[component]
pub fn ToolRail(studio: Studio) -> impl IntoView {
    let value = Binding::controlled(
        Signal::derive_local(move || vec![studio.effective_tool().key().to_owned()]),
        move |value: Vec<String>| {
            if let Some(tool) = value.first().and_then(|key| Tool::from_key(key)) {
                Studio::put(studio.tool, tool);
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
                            class = "ps-tools__item"
                        ) {
                            Lucide(icon = tool.icon(), size = IconSize::Sm)
                        }
                    }
                    TooltipContent(
                        class = "ps-tip",
                        placement = Placement::new(Side::Right, Align::Center)
                    ) {
                        text {{tool.label()}}
                        Kbd {{tool.shortcut().to_string()}}
                    }
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "ps-rail") {
            ToggleGroup(
                value = value,
                size = ToggleSize::Sm,
                spacing = 0.5,
                orientation = Orientation::Vertical,
                label = "Tools",
                class = "ps-tools"
            ) {
                {items}
            }
        }
    }
}
