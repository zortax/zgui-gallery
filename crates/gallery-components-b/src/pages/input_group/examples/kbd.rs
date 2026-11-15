use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn InputGroupKbd() -> impl IntoView {
    view! {
        InputGroup {
            InputGroupAddon {
                Lucide(icon = lucide::SEARCH)
            }
            InputGroupInput(placeholder = "Search documentation", a11y:label = "Search")
            InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                KbdGroup {
                    Kbd {"Ctrl"}
                    Kbd {"K"}
                }
            }
        }
    }
}
