use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::format;
use super::partitioner::Partitioner;

/// The shown disk: its model, path, size and connection on one line each, and its health. Both
/// lines ellipsize, so a longer model name moves nothing.
#[component]
pub fn DeviceHead(parts: Partitioner) -> impl IntoView {
    let dev = move || parts.dev();
    let facts = move || {
        let d = dev();
        format!(
            "{} · {} ({}) · {}",
            d.path(),
            format::size(d.size),
            format::sold(d.bytes),
            d.link
        )
    };

    view! {
        row(class = "dpart-dev") {
            column(class = "dpart-dev__titles") {
                text(class = "dpart-dev__model") {{move || dev().model}}
                text(class = "dpart-dev__facts") {{facts}}
            }
            spacer()
            Badge(variant = BadgeVariant::Outline, class = "dpart-dev__table") {
                {move || format!("{} table", dev().table.name().to_uppercase().replace("MSDOS", "MBR"))}
            }
            row(class = "dpart-dev__smart", attr:data-smart = move || Some(dev().smart.slug().to_owned())) {
                box(class = "dpart-dot", attr:data-smart = move || Some(dev().smart.slug().to_owned()))
                text {{move || dev().smart_note}}
            }
        }
    }
}
