use zgui::prelude::*;
use zgui::{component, view};

use super::data::VOLUMES;
use super::format;
use super::usage::Usage;

/// How full a volume is: a bar and the used and free space, each in a slot of fixed width.
/// Deleting from the collector moves both.
#[component]
pub fn VolumeMeter(
    usage: Usage,
    /// Which volume; the one shown when not given.
    #[prop(optional)]
    volume: Option<usize>,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    let index = move || volume.unwrap_or_else(|| usage.volume.get());
    let used = move || {
        let v = &VOLUMES[index()];
        usage.totals.with(|t| t[index()]) + v.elsewhere
    };
    let capacity = move || VOLUMES[index()].capacity;
    let fill = move || format!("scaleX({:.4})", used() as f64 / capacity() as f64);
    let full = move || (used() as f64 / capacity() as f64 > 0.85).then(|| "true".to_owned());

    view! {
        column(class = "dusage-meter", class = class) {
            box(class = "dusage-meter__track", attr:data-full = full) {
                box(class = "dusage-meter__fill", style:transform = move || Some(fill()))
            }
            row(class = "dusage-meter__nums") {
                text(class = "dusage-meter__used") {{move || format!("{} of {}", format::bytes(used()), format::bytes(capacity()))}}
                text(class = "dusage-meter__free") {{move || format!("{} free", format::bytes(capacity().saturating_sub(used())))}}
            }
        }
    }
}
