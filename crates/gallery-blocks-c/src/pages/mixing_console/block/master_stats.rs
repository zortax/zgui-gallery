use zgui::prelude::*;
use zgui::{component, view};

use super::mixer::Mixer;
use super::plugin::Plugin;

/// The master's figures where a strip has its sends and pan: short-term loudness, the limiter's
/// gain reduction and its ceiling. Each value has a slot of fixed width, and the limiter's line
/// says when it is bypassed rather than disappearing.
#[component]
pub fn MasterStats(mixer: Mixer) -> impl IntoView {
    let master = mixer.channel(super::data::MASTER);
    let limiting = move || {
        master.inserts.with(|inserts| {
            inserts
                .iter()
                .any(|insert| insert.plugin == Plugin::Limiter && !insert.bypassed)
        })
    };
    let loudness = move || {
        let lufs = mixer.loudness.get();
        if lufs <= -59.9 {
            "-∞".to_owned()
        } else {
            format!("{lufs:.1}")
        }
    };
    let reduction = move || {
        let gr = mixer.reduction.get();
        if gr < 0.05 {
            "0.0".to_owned()
        } else {
            format!("-{gr:.1}")
        }
    };
    view! {
        column(class = "mx-stats") {
            row(class = "mx-stats__row") {
                text(class = "mx-stats__label") {"Short-term"}
                text(class = "mx-stats__value mx-stats__value--lufs") {{move || loudness()}}
                text(class = "mx-stats__unit") {"LUFS"}
            }
            row(class = "mx-stats__row") {
                text(class = "mx-stats__label") {"Limiter GR"}
                text(class = "mx-stats__value mx-stats__value--gr") {{move || reduction()}}
                text(class = "mx-stats__unit") {"dB"}
            }
            row(class = "mx-stats__row") {
                text(class = "mx-stats__label") {"Ceiling"}
                text(class = "mx-stats__value") {"-0.3"}
                text(class = "mx-stats__unit") {"dBTP"}
            }
            // Both states share one cell, so the line keeps its width whichever shows.
            stack(
                class = "mx-stats__state",
                attr:data-limiting = move || limiting().then(|| "true".to_owned())
            ) {
                text(class = "mx-stats__on") {"Limiter active"}
                text(class = "mx-stats__off") {"Limiter bypassed"}
            }
        }
    }
}
