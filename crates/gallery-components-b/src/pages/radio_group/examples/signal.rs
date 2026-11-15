use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("signal.css");

#[component]
pub fn RadioGroupSignal() -> impl IntoView {
    install_stylesheet("example-radio-group-signal", CSS);
    // The group writes `align`, the preview reads it, and the reset button writes it too.
    let align = RwSignal::new_local(String::from("left"));

    view! {
        row(class = "align") {
            column(class = "doc-stack") {
                RadioGroup(value = align, label = "Text alignment") {
                    row(class = "align__choice") {
                        RadioGroupItem(value = "left", label = "Left")
                        text {"Left"}
                    }
                    row(class = "align__choice") {
                        RadioGroupItem(value = "center", label = "Centre")
                        text {"Centre"}
                    }
                    row(class = "align__choice") {
                        RadioGroupItem(value = "right", label = "Right")
                        text {"Right"}
                    }
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| align.set("left".to_owned())
                ) {"Reset"}
            }
            column(class = "align__preview", attr:data-align = move || Some(align.get())) {
                text(class = "align__heading") {"Quarterly update"}
                text(class = "align__line") {"Revenue grew 12% on the quarter."}
                text(class = "align__line") {"Churn fell to 2.1%."}
            }
        }
    }
}
