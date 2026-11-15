use zgui::prelude::*;
use zgui::{component, view};

use super::format;
use super::kind::Kind;
use super::sun_layer::SunLayerProps;
use super::sun_marks::SunMarksProps;
use super::sun_names::SunNamesProps;
use super::usage::Usage;

/// The sunburst: a canvas per file type, the marks over them, the names of the bigger
/// segments, and the folder's name and size in the hole, which a click goes up from. A zoom scales the rings in from the middle or back
/// out to it, by the same transition the treemap's zoom uses.
#[component]
pub fn SunView(usage: Usage) -> impl IntoView {
    let layers = Kind::ALL
        .iter()
        .map(|&kind| view! { SunLayer(usage = usage, kind = kind) }.into_view())
        .collect::<Vec<_>>();
    let zoom = move || {
        usage.zoom.with(|z| {
            z.as_ref()
                .map(|z| if z.deeper { "in" } else { "out" }.to_owned())
        })
    };
    let hole = move |pick: fn(f64, f64, f64) -> f64| {
        let rings = usage.rings();
        Some(format!(
            "{:.1}px",
            pick(rings.centre.x, rings.centre.y, rings.hole)
        ))
    };
    let name = move || usage.name(usage.folder.get());
    let size = move || {
        usage
            .sizes
            .with(|s| format::bytes(s.bytes(usage.folder.get())))
    };
    let at_top = move || (usage.folder.get() == 0).then(|| "true".to_owned());

    view! {
        box(class = "dusage-sun", attr:data-zoom = zoom) {
            {layers}
            SunMarks(usage = usage)
            SunNames(usage = usage)
            column(
                class = "dusage-sun__hole",
                attr:data-top = at_top,
                style:left = move || hole(|x, _, r| x - r),
                style:top = move || hole(|_, y, r| y - r),
                style:width = move || hole(|_, _, r| r * 2.0),
                style:height = move || hole(|_, _, r| r * 2.0)
            ) {
                text(class = "dusage-sun__name") {{move || name()}}
                text(class = "dusage-sun__size") {{move || size()}}
                text(class = "dusage-sun__up") {"Click to go up"}
            }
        }
    }
}
