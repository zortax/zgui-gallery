use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_icons::prelude::*;

const CSS: &str = include_str!("custom.css");

/// A filled heart in the set's 24-unit square. An icon is one outline filled with the
/// non-zero rule, so it costs one path string and nothing else.
const HEART: IconData = IconData::new(
    "heart",
    24.0,
    "M12 21 L10.6 19.7 C5.4 15 2 11.9 2 8.4 C2 5.4 4.4 3 7.4 3 C9.1 3 10.8 3.8 12 5.1 \
     C13.2 3.8 14.9 3 16.6 3 C19.6 3 22 5.4 22 8.4 C22 11.9 18.6 15 13.4 19.7 Z",
);

/// A lightning bolt, likewise one closed outline.
const BOLT: IconData = IconData::new("bolt", 24.0, "M13 2 L4 14 L11 14 L10 22 L19 10 L12 10 Z");

/// A ring: an outer circle and an inner one wound the other way, so the middle stays empty.
const RING: IconData = IconData::new(
    "ring",
    24.0,
    "M12 3 C16.971 3 21 7.029 21 12 C21 16.971 16.971 21 12 21 C7.029 21 3 16.971 3 12 \
     C3 7.029 7.029 3 12 3 Z M12 7 C9.239 7 7 9.239 7 12 C7 14.761 9.239 17 12 17 \
     C14.761 17 17 14.761 17 12 C17 9.239 14.761 7 12 7 Z",
);

#[component]
pub fn IconCustom() -> impl IntoView {
    install_stylesheet("example-icon-custom", CSS);

    view! {
        row(class = "icon-custom") {
            column(class = "icon-custom__case icon-custom__heart") {
                Icon(icon = HEART, size = IconSize::Xl, label = "Favourite")
                text {"heart"}
            }
            column(class = "icon-custom__case icon-custom__bolt") {
                Icon(icon = BOLT, size = IconSize::Xl, label = "Fast")
                text {"bolt"}
            }
            column(class = "icon-custom__case") {
                Icon(icon = RING, size = IconSize::Xl, label = "Ring")
                text {"ring"}
            }
        }
    }
}
