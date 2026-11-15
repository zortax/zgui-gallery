use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Alert has two variants. More tones are a class each, built from the theme's tokens.
const CSS: &str = include_str!("tones.css");

#[component]
pub fn AlertTones() -> impl IntoView {
    install_stylesheet("example-alert-tones", CSS);

    view! {
        column(class = "alert-tones") {
            Alert(live = false, icon = false, class = "tone-success") {
                Lucide(icon = lucide::CIRCLE_CHECK, class = "zui-alert__icon")
                AlertTitle {"Payment received"}
                AlertDescription {"Invoice INV-2041 was paid on 12 October."}
            }
            Alert(live = false, icon = false, class = "tone-warning") {
                Lucide(icon = lucide::TRIANGLE_ALERT, class = "zui-alert__icon")
                AlertTitle {"Storage almost full"}
                AlertDescription {"You have used 9.2 GB of 10 GB. Old builds are removed first."}
            }
            Alert(live = false, icon = false, class = "tone-info") {
                Lucide(icon = lucide::INFO, class = "zui-alert__icon")
                AlertTitle {"Scheduled maintenance"}
                AlertDescription {"The dashboard is read-only on Sunday from 02:00 to 03:00 UTC."}
            }
        }
    }
}
