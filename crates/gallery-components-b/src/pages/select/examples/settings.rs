use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("settings.css");

#[component]
pub fn SelectSettings() -> impl IntoView {
    install_stylesheet("example-select-settings", CSS);

    view! {
        Card(class = "prefs") {
            CardHeader {
                CardTitle {"Regional settings"}
                CardDescription {"How dates, numbers and the week appear to you."}
            }
            CardContent(class = "prefs__rows") {
                PrefRow(title = "Language", detail = "Used across the interface.") {
                    Select(default_value = "en-gb") {
                        SelectTrigger(label = "Language", class = "prefs__select") {
                            SelectValue()
                        }
                        SelectContent {
                            SelectItem(value = "en-gb") {"English (UK)"}
                            SelectItem(value = "en-us") {"English (US)"}
                            SelectItem(value = "de-de") {"Deutsch"}
                            SelectItem(value = "es-es") {"Español"}
                        }
                    }
                }
                PrefRow(title = "Date format", detail = "Shown in tables and exports.") {
                    Select(default_value = "dmy") {
                        SelectTrigger(label = "Date format", class = "prefs__select") {
                            SelectValue()
                        }
                        SelectContent {
                            SelectItem(value = "dmy") {"15/10/2026"}
                            SelectItem(value = "mdy") {"10/15/2026"}
                            SelectItem(value = "iso") {"2026-10-15"}
                        }
                    }
                }
                PrefRow(title = "Week starts on", detail = "For calendars and reports.") {
                    Select(default_value = "monday") {
                        SelectTrigger(label = "Week starts on", class = "prefs__select") {
                            SelectValue()
                        }
                        SelectContent {
                            SelectItem(value = "saturday") {"Saturday"}
                            SelectItem(value = "sunday") {"Sunday"}
                            SelectItem(value = "monday") {"Monday"}
                        }
                    }
                }
            }
        }
    }
}

/// A title and a line of detail, with the control on the right.
#[component]
fn PrefRow(title: &'static str, detail: &'static str, children: Children) -> impl IntoView {
    view! {
        row(class = "prefs__row") {
            column(class = "prefs__text") {
                text(class = "prefs__title") {{title}}
                text(class = "prefs__detail") {{detail}}
            }
            {children.into_view_once()}
        }
    }
}
