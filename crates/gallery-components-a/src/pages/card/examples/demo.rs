use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

#[component]
pub fn CardDemo() -> impl IntoView {
    install_stylesheet("example-card-demo", CSS);
    let name = NodeRef::new();
    let name_label = NodeRef::new();
    let framework_label = NodeRef::new();

    view! {
        Card(class = "project-card") {
            CardHeader {
                CardTitle {"Create project"}
                CardDescription {"Deploy your new project in one click."}
            }
            CardContent {
                column(class = "project-card__fields") {
                    column(class = "project-card__field") {
                        Label(node_ref = name_label, control = name) {"Name"}
                        Input(
                            node_ref = name,
                            labelled_by = name_label,
                            placeholder = "Name of your project"
                        )
                    }
                    column(class = "project-card__field") {
                        Label(node_ref = framework_label) {"Framework"}
                        Select(default_value = "zgui") {
                            SelectTrigger(labelled_by = framework_label, class = "full-width") {
                                SelectValue(placeholder = "Select")
                            }
                            SelectContent {
                                SelectItem(value = "zgui") {"zgui"}
                                SelectItem(value = "tauri") {"Tauri"}
                                SelectItem(value = "egui") {"egui"}
                                SelectItem(value = "iced") {"Iced"}
                            }
                        }
                    }
                }
            }
            CardFooter(class = "project-card__footer") {
                Button(variant = ButtonVariant::Outline) {"Cancel"}
                Button {
                    Lucide(icon = lucide::ROCKET)
                    "Deploy"
                }
            }
        }
    }
}
