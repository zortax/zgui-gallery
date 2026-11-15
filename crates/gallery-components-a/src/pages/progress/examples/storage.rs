use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("storage.css");

#[component]
pub fn ProgressStorage() -> impl IntoView {
    install_stylesheet("example-progress-storage", CSS);

    view! {
        Card(class = "storage") {
            CardHeader {
                CardTitle {"Storage"}
                CardDescription {"7.4 GB of 10 GB used"}
                CardAction {
                    Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Upgrade"}
                }
            }
            CardContent(class = "storage__body") {
                Progress(value = Some(74.0), label = "Storage used", class = "storage__bar")
                row(class = "storage__legend") {
                    Usage(icon = lucide::IMAGE, name = "Photos", amount = "4.1 GB")
                    Usage(icon = lucide::FILE_TEXT, name = "Documents", amount = "2.2 GB")
                    Usage(icon = lucide::MUSIC, name = "Audio", amount = "1.1 GB")
                }
            }
            CardFooter(class = "storage__footer") {
                Lucide(icon = lucide::TRIANGLE_ALERT, class = "storage__warning")
                text {"Above 90% full, new uploads are paused."}
            }
        }
    }
}

/// One category of the legend.
#[component]
fn Usage(icon: &'static str, name: &'static str, amount: &'static str) -> impl IntoView {
    view! {
        row(class = "storage__usage") {
            Lucide(icon = icon)
            column {
                text(class = "storage__name") {{name}}
                text(class = "storage__amount") {{amount}}
            }
        }
    }
}
