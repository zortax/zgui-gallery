use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::{arrow, chevron, mark, status, ui};

const CSS: &str = include_str!("set.css");

/// Every icon zgui-ui-icons ships, by module.
const SET: &[(&str, &[(&str, IconData)])] = &[
    (
        "arrow",
        &[
            ("ARROW_UP", arrow::ARROW_UP),
            ("ARROW_DOWN", arrow::ARROW_DOWN),
            ("ARROW_LEFT", arrow::ARROW_LEFT),
            ("ARROW_RIGHT", arrow::ARROW_RIGHT),
        ],
    ),
    (
        "chevron",
        &[
            ("CHEVRON_UP", chevron::CHEVRON_UP),
            ("CHEVRON_DOWN", chevron::CHEVRON_DOWN),
            ("CHEVRON_LEFT", chevron::CHEVRON_LEFT),
            ("CHEVRON_RIGHT", chevron::CHEVRON_RIGHT),
        ],
    ),
    (
        "mark",
        &[
            ("CHECK", mark::CHECK),
            ("MINUS", mark::MINUS),
            ("PLUS", mark::PLUS),
            ("CROSS", mark::CROSS),
            ("DISC", mark::DISC),
            ("DOT", mark::DOT),
        ],
    ),
    (
        "status",
        &[
            ("ALERT_CIRCLE", status::ALERT_CIRCLE),
            ("ALERT_TRIANGLE", status::ALERT_TRIANGLE),
            ("INFO", status::INFO),
            ("CHECK_CIRCLE", status::CHECK_CIRCLE),
            ("CROSS_CIRCLE", status::CROSS_CIRCLE),
        ],
    ),
    (
        "ui",
        &[
            ("SEARCH", ui::SEARCH),
            ("SPINNER", ui::SPINNER),
            ("ELLIPSIS", ui::ELLIPSIS),
            ("PANEL_LEFT", ui::PANEL_LEFT),
        ],
    ),
];

#[component]
pub fn IconSet() -> impl IntoView {
    install_stylesheet("example-icon-set", CSS);

    view! {
        column(class = "icon-set") {
            {SET
                .iter()
                .map(|(module, icons)| {
                    view! {
                        column(class = "icon-set__group") {
                            text(class = "icon-set__module") {{format!("set::{module}")}}
                            box(class = "icon-set__grid") {
                                {icons
                                    .iter()
                                    .map(|(name, icon)| {
                                        view! {
                                            column(class = "icon-set__tile") {
                                                Icon(icon = *icon, size = IconSize::Lg)
                                                text(class = "icon-set__name") {{*name}}
                                            }
                                        }
                                        .into_view()
                                    })
                                    .collect::<Vec<_>>()}
                            }
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
