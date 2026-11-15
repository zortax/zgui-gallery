use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn FieldCheckboxes() -> impl IntoView {
    view! {
        // A group inside a group sets its fields closer together.
        FieldGroup {
            FieldSet {
                // The Label variant is the smaller legend, for one question with several answers.
                FieldLegend(variant = FieldLegendVariant::Label) {"Show these items on the desktop"}
                FieldDescription {"Select the items you want to show."}
                FieldGroup {
                    Field(orientation = FieldOrientation::Horizontal) {
                        Checkbox(default_checked = Checked::Yes, a11y:label = "Hard disks")
                        FieldLabel {"Hard disks"}
                    }
                    Field(orientation = FieldOrientation::Horizontal) {
                        Checkbox(default_checked = Checked::Yes, a11y:label = "External disks")
                        FieldLabel {"External disks"}
                    }
                    Field(orientation = FieldOrientation::Horizontal) {
                        Checkbox(a11y:label = "CDs, DVDs and iPods")
                        FieldLabel {"CDs, DVDs and iPods"}
                    }
                    Field(orientation = FieldOrientation::Horizontal) {
                        Checkbox(a11y:label = "Connected servers")
                        FieldLabel {"Connected servers"}
                    }
                }
            }
        }
    }
}
