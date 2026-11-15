use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn CollapsibleSettings() -> impl IntoView {
    install_stylesheet("example-collapsible-settings", include_str!("settings.css"));

    view! {
        Card(class = "collapsible-settings") {
            CardHeader {
                CardTitle {"Create a webhook"}
                CardDescription {"We send a POST request to this URL for every event."}
            }
            CardContent {
                column(class = "collapsible-settings__fields") {
                    column(class = "collapsible-settings__field") {
                        Label {"Payload URL"}
                        Input(label = "Payload URL", placeholder = "https://example.com/hooks")
                    }
                    Collapsible {
                        CollapsibleTrigger(class = "collapsible-settings__advanced") {
                            Lucide(
                                icon = lucide::CHEVRON_RIGHT,
                                class = "collapsible-settings__chevron"
                            )
                            "Advanced options"
                        }
                        CollapsibleContent {
                            column(class = "collapsible-settings__more") {
                                column(class = "collapsible-settings__field") {
                                    Label {"Secret"}
                                    Input(
                                        label = "Secret",
                                        placeholder = "Used to sign each payload"
                                    )
                                }
                                row(class = "collapsible-settings__switch") {
                                    Label {"Verify TLS certificates"}
                                    Switch(default_checked = true, a11y:label = "Verify TLS")
                                }
                            }
                        }
                    }
                }
            }
            CardFooter {
                Button {"Add webhook"}
            }
        }
    }
}
