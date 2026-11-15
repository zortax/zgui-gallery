use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn InputGroupTexts() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            InputGroup {
                InputGroupAddon {
                    InputGroupText {"https://"}
                }
                InputGroupInput(placeholder = "your-site", a11y:label = "Website")
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupText {".zgui.app"}
                }
            }
            InputGroup {
                InputGroupAddon {
                    InputGroupText {"$"}
                }
                InputGroupInput(default_value = "49.00", a11y:label = "Price")
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupText {"USD"}
                }
            }
            InputGroup {
                InputGroupInput(default_value = "2.4", a11y:label = "Parcel weight")
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupText {"kg"}
                }
            }
            InputGroup {
                InputGroupAddon {
                    InputGroupText {"@"}
                }
                InputGroupInput(placeholder = "username", a11y:label = "Username")
            }
        }
    }
}
