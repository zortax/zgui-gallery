use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::model::View;
use super::planner::Planner;

/// Today, back and on, what is on screen, and the view switch.
///
/// The buttons come before the title, and the title takes whatever room is left and ellipsizes,
/// so a longer week name never moves a button.
#[component]
pub fn Header(planner: Planner) -> impl IntoView {
    let unit = move || match planner.view.get() {
        View::Day => "day",
        View::Week => "week",
        View::Month => "month",
    };
    // The switch speaks in strings; pressing the open view again keeps it open.
    let view_key = Binding::controlled(
        Signal::derive_local(move || vec![planner.view.get().key().to_owned()]),
        move |keys: Vec<String>| {
            if let Some(key) = keys.first() {
                planner.set_view(View::from_key(key));
            }
        },
    );

    view! {
        row(class = "wcal-header") {
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                class = "wcal-today",
                on:click = move |_| planner.go_today()
            ) {"Today"}
            row(class = "wcal-steps") {
                Step(planner = planner, by = -1, icon = lucide::CHEVRON_LEFT, unit = Signal::derive_local(move || format!("Previous {}", unit())))
                Step(planner = planner, by = 1, icon = lucide::CHEVRON_RIGHT, unit = Signal::derive_local(move || format!("Next {}", unit())))
            }
            column(class = "wcal-heading") {
                text(class = "wcal-title") {{move || planner.title()}}
                text(class = "wcal-subtitle") {{move || planner.subtitle()}}
            }
            ToggleGroup(
                value = view_key,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                label = "View",
                class = "wcal-switch"
            ) {
                ToggleGroupItem(value = "day", class = "wcal-switch__item") {"Day"}
                ToggleGroupItem(value = "week", class = "wcal-switch__item") {"Week"}
                ToggleGroupItem(value = "month", class = "wcal-switch__item") {"Month"}
            }
        }
    }
}

/// A chevron that steps the view back or on, named in a tooltip for what it steps by.
#[component]
fn Step(
    planner: Planner,
    by: i32,
    icon: &'static str,
    unit: Signal<String, LocalStorage>,
) -> impl IntoView {
    view! {
        Tooltip {
            TooltipTrigger {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = move || unit.get(),
                    on:click = move |_| planner.step(by)
                ) {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
            }
            TooltipContent {{move || unit.get()}}
        }
    }
}
