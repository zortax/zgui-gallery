use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::{arrow, chevron, mark, status, ui};

/// The whole set, by module. Each icon is a separate `const`: a program links only the ones it
/// names.
const SET: &[(&str, &[IconData])] = &[
    (
        "arrow",
        &[
            arrow::ARROW_UP,
            arrow::ARROW_DOWN,
            arrow::ARROW_LEFT,
            arrow::ARROW_RIGHT,
        ],
    ),
    (
        "chevron",
        &[
            chevron::CHEVRON_UP,
            chevron::CHEVRON_DOWN,
            chevron::CHEVRON_LEFT,
            chevron::CHEVRON_RIGHT,
        ],
    ),
    (
        "mark",
        &[
            mark::CHECK,
            mark::MINUS,
            mark::PLUS,
            mark::CROSS,
            mark::DISC,
            mark::DOT,
        ],
    ),
    (
        "status",
        &[
            status::ALERT_CIRCLE,
            status::ALERT_TRIANGLE,
            status::INFO,
            status::CHECK_CIRCLE,
            status::CROSS_CIRCLE,
        ],
    ),
    (
        "ui",
        &[ui::SEARCH, ui::SPINNER, ui::ELLIPSIS, ui::PANEL_LEFT],
    ),
];

#[component]
pub fn IconSet() -> impl IntoView {
    install_stylesheet("example-icons-set", include_str!("icon_set.css"));

    view! {
        column(class = "icon-set") {
            {SET
                .iter()
                .map(|(module, icons)| view! {
                    row(class = "icon-set__group") {
                        text(class = "icon-set__module") {{format!("set::{module}")}}
                        row(class = "icon-set__icons") {
                            {icons
                                .iter()
                                .map(|icon| view! {
                                    column(class = "icon-set__cell") {
                                        Icon(icon = *icon, size = IconSize::Xl, label = icon.name())
                                        text(class = "icon-set__name") {{icon.name()}}
                                    }
                                }.into_view())
                                .collect::<Vec<_>>()}
                        }
                    }
                }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}
