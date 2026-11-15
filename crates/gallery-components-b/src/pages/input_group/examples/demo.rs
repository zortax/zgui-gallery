use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");
const COMPONENTS: [&str; 12] = [
    "Accordion",
    "Button",
    "Calendar",
    "Checkbox",
    "Combobox",
    "Date Picker",
    "Dialog",
    "Input",
    "Select",
    "Slider",
    "Switch",
    "Textarea",
];

#[component]
pub fn InputGroupDemo() -> impl IntoView {
    install_stylesheet("example-input-group-demo", CSS);
    let query = RwSignal::new_local(String::new());
    let matches = move || {
        let query = query.get().to_lowercase();
        COMPONENTS
            .iter()
            .filter(|name| name.to_lowercase().contains(&query))
            .count()
    };

    view! {
        column(class = "input-group-demo") {
            InputGroup {
                InputGroupAddon {
                    Lucide(icon = lucide::SEARCH)
                }
                InputGroupInput(
                    value = query,
                    placeholder = "Search components…",
                    a11y:label = "Search components"
                )
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupText {{move || format!("{} results", matches())}}
                }
            }
        }
    }
}
