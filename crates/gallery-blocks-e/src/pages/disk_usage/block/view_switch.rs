use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::usage::{Phase, Usage, View};

/// Treemap or sunburst. A single-choice toggle group that always keeps one on; its items are
/// icons, named by their tooltips and their accessible labels.
#[component]
pub fn ViewSwitch(usage: Usage) -> impl IntoView {
    let value = Binding::controlled(
        Signal::derive_local(move || vec![usage.view.get().key().to_owned()]),
        move |keys: Vec<String>| {
            let view = match keys.first().map(String::as_str) {
                Some("treemap") => View::Treemap,
                Some("sunburst") => View::Sunburst,
                // Pressing the one that is on would leave none; the view stays.
                _ => return,
            };
            usage.hovered.set(None);
            usage.view.set(view);
        },
    );
    let choosing = Signal::derive_local(move || usage.phase.get() == Phase::Choose);

    view! {
        ToggleGroup(
            value = value,
            variant = ToggleVariant::Outline,
            size = ToggleSize::Sm,
            disabled = choosing,
            label = "View",
            class = "dusage-switch"
        ) {
            Tooltip {
                TooltipTrigger {
                    ToggleGroupItem(value = "treemap", label = "Treemap", class = "dusage-switch__treemap") {
                        Lucide(icon = lucide::LAYOUT_DASHBOARD, size = IconSize::Sm)
                    }
                }
                TooltipContent {"Treemap"}
            }
            Tooltip {
                TooltipTrigger {
                    ToggleGroupItem(value = "sunburst", label = "Sunburst", class = "dusage-switch__sunburst") {
                        Lucide(icon = lucide::SUN, size = IconSize::Sm)
                    }
                }
                TooltipContent {"Sunburst"}
            }
        }
    }
}
