use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("scroll.css");

const ZONES: [(&str, &str); 16] = [
    ("pacific/honolulu", "Honolulu (GMT−10)"),
    ("america/anchorage", "Anchorage (GMT−8)"),
    ("america/los_angeles", "Los Angeles (GMT−7)"),
    ("america/denver", "Denver (GMT−6)"),
    ("america/chicago", "Chicago (GMT−5)"),
    ("america/new_york", "New York (GMT−4)"),
    ("america/sao_paulo", "São Paulo (GMT−3)"),
    ("europe/london", "London (GMT+1)"),
    ("europe/paris", "Paris (GMT+2)"),
    ("europe/istanbul", "Istanbul (GMT+3)"),
    ("asia/dubai", "Dubai (GMT+4)"),
    ("asia/kolkata", "Kolkata (GMT+5:30)"),
    ("asia/singapore", "Singapore (GMT+8)"),
    ("asia/tokyo", "Tokyo (GMT+9)"),
    ("australia/sydney", "Sydney (GMT+11)"),
    ("pacific/auckland", "Auckland (GMT+13)"),
];

#[component]
pub fn SelectScroll() -> impl IntoView {
    install_stylesheet("example-select-scroll", CSS);

    view! {
        Select(default_value = "europe/london") {
            SelectTrigger(
                label = "Time zone",
                class = "zone-trigger",
                class = "shot-zone" // gallery:hide
            ) {
                SelectValue()
            }
            // The list scrolls inside a height the class sets.
            SelectContent(class = "zone-list") {
                {ZONES
                    .iter()
                    .map(|(value, name)| view! { SelectItem(value = *value) {{*name}} }.into_view())
                    .collect::<Vec<_>>()}
            }
        }
    }
}
