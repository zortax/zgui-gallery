use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("label.css");

#[component]
pub fn LabelControls() -> impl IntoView {
    install_stylesheet("example-label", CSS);
    let (airplane, airplane_label) = (NodeRef::new(), NodeRef::new());
    let (comfortable, comfortable_label) = (NodeRef::new(), NodeRef::new());
    let (compact, compact_label) = (NodeRef::new(), NodeRef::new());

    view! {
        column(class = "label-fields") {
            row(class = "label-row") {
                Switch(node_ref = airplane, labelled_by = airplane_label)
                Label(node_ref = airplane_label, control = airplane) {"Airplane mode"}
            }
            RadioGroup(default_value = "comfortable", label = "Density") {
                row(class = "label-row") {
                    RadioGroupItem(
                        value = "comfortable",
                        node_ref = comfortable,
                        labelled_by = comfortable_label
                    )
                    Label(node_ref = comfortable_label, control = comfortable) {"Comfortable"}
                }
                row(class = "label-row") {
                    RadioGroupItem(
                        value = "compact",
                        node_ref = compact,
                        labelled_by = compact_label
                    )
                    Label(node_ref = compact_label, control = compact) {"Compact"}
                }
            }
        }
    }
}
