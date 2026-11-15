use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::console::Console;
use super::level_chip::LevelChipProps;
use super::line::{Level, grouped};

/// Which levels the list shows, each with how many lines of it the current source and time
/// range hold, and a reset for every filter. Each toggle wears the same chip as the rows, so the
/// filter doubles as the legend.
///
/// Each count sits in a slot of six tabular figures, so the items keep their width while the
/// numbers climb.
#[component]
pub fn LevelBar(console: Console) -> impl IntoView {
    let value = Binding::controlled(
        Signal::derive_local(move || {
            let mask = console.levels.get();
            Level::ALL
                .into_iter()
                .filter(|level| mask & level.bit() != 0)
                .map(|level| level.key().to_owned())
                .collect::<Vec<_>>()
        }),
        move |keys: Vec<String>| {
            let mask = keys
                .iter()
                .filter_map(|key| Level::from_key(key))
                .fold(0, |mask, level| mask | level.bit());
            console.set_levels(mask);
        },
    );
    let items = Level::ALL
        .into_iter()
        .map(|level| {
            let count = move || grouped(console.level_counts.with(|c| c[level.index()]));
            view! {
                ToggleGroupItem(value = level.key(), label = level.label(), class = "logcon-level", attr:data-level = level.key()) {
                    LevelChip(level = level)
                    text(class = "logcon-level__count") {{move || count()}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let unfiltered = Signal::derive_local(move || !console.filtered());

    view! {
        row(class = "logcon-levels") {
            ToggleGroup(
                value = value,
                selection = ToggleSelection::Multiple,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                spacing = 0.5,
                label = "Levels",
                class = "logcon-levels__group"
            ) {
                {items}
            }
            spacer()
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "logcon-reset",
                        disabled = unfiltered,
                        a11y:label = "Reset filters",
                        on:click = move |_| console.reset_filters()
                    ) {
                        Lucide(icon = lucide::ROTATE_CCW)
                    }
                }
                TooltipContent {"Reset filters"}
            }
        }
    }
}
