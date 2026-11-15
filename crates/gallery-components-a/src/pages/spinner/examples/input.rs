use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("input.css");

#[component]
pub fn SpinnerInInput() -> impl IntoView {
    install_stylesheet("example-spinner-input", CSS);

    view! {
        column(class = "spin-fields") {
            InputGroup {
                InputGroupAddon {
                    Lucide(icon = lucide::SEARCH)
                }
                InputGroupInput(default_value = "quarterly report", a11y:label = "Search")
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    Spinner(label = "Searching")
                }
            }
            InputGroup {
                InputGroupAddon {
                    InputGroupText {"zgui.dev/"}
                }
                InputGroupInput(default_value = "mei", a11y:label = "Username")
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupText {"Checking…"}
                    Spinner(label = "Checking availability")
                }
            }
        }
    }
}
