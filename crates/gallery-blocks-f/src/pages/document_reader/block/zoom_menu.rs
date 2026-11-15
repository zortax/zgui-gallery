use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::geometry::Zoom;
use super::reader::Reader;

/// The zoom levels the menu offers, as percentages.
const LEVELS: [u16; 8] = [50, 75, 100, 125, 150, 200, 300, 400];

/// The zoom as a menu: its trigger shows the percentage in a slot as wide as "400%", and the
/// menu fits the width, fits the page or picks a level. A zoom the wheel left between two levels
/// shows in the trigger with no item ticked.
#[component]
pub fn ZoomMenu(reader: Reader) -> impl IntoView {
    let choice = Binding::controlled(
        Signal::derive_local(move || match reader.zoom.get() {
            Zoom::FitWidth => "width".to_owned(),
            Zoom::FitPage => "page".to_owned(),
            Zoom::Scale(s) => format!("{:.0}", s * 100.0),
        }),
        move |key: String| {
            let zoom = match key.as_str() {
                "width" => Zoom::FitWidth,
                "page" => Zoom::FitPage,
                level => Zoom::Scale(level.parse::<f32>().unwrap_or(100.0) / 100.0),
            };
            reader.set_zoom(zoom, None);
        },
    );
    view! {
        DropdownMenu {
            DropdownMenuTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "reader-zoom",
                a11y:label = move || format!("Zoom {}", reader.percent())
            ) {
                box(class = "reader-zoom__value") {
                    text(class = "reader-zoom__widest") {"400%"}
                    text {{move || reader.percent()}}
                }
                Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm)
            }
            DropdownMenuContent(class = "reader-zoom-menu") {
                ZoomItems(choice = choice)
            }
        }
    }
}

/// Menu content is rebuilt each time it opens, so its items are built by a component of their
/// own rather than captured.
#[component]
fn ZoomItems(choice: Binding<String>) -> impl IntoView {
    view! {
        MenuRadioGroup(value = choice, label = "Zoom") {
            MenuRadioItem(value = "width") {"Fit width" MenuShortcut {"Ctrl+8"}}
            MenuRadioItem(value = "page") {"Fit page" MenuShortcut {"Ctrl+9"}}
            MenuSeparator()
            LevelItems()
        }
    }
}

/// The fixed levels, each with its percentage.
#[component]
fn LevelItems() -> impl IntoView {
    LEVELS
        .iter()
        .map(|level| {
            let shortcut = (*level == 100).then(|| view! { MenuShortcut {"Ctrl+0"} }.into_view());
            view! {
                MenuRadioItem(value = level.to_string()) {{{format!("{level}%")}} {shortcut}}
            }
            .into_view()
        })
        .collect::<Vec<_>>()
}
