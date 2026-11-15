use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("actions.css");

#[component]
pub fn AlertActions() -> impl IntoView {
    install_stylesheet("example-alert-actions", CSS);
    let dismissed = RwSignal::new_local(false);

    view! {
        column(class = "alert-actions") {
            if move || !dismissed.get() {
                Alert(live = false, icon = false, class = "dismissible") {
                    Lucide(icon = lucide::ROCKET, class = "zui-alert__icon")
                    AlertTitle {"Version 2.4 is available"}
                    AlertDescription {
                        text {"Faster startup, a new command palette and 38 fixes."}
                        row(class = "alert-actions__buttons") {
                            Button(size = ButtonSize::Sm) {"Restart to update"}
                            Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                                "Release notes"
                            }
                        }
                    }
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconXs,
                        class = "dismissible__close",
                        a11y:label = "Dismiss",
                        on:click = move |_| dismissed.set(true)
                    ) {
                        Lucide(icon = lucide::X)
                    }
                }
            } else {
                Button(variant = ButtonVariant::Outline, on:click = move |_| dismissed.set(false)) {
                    "Show the alert again"
                }
            }
        }
    }
}
