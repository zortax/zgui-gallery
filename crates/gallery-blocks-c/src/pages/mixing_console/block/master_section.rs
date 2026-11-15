use zgui::prelude::*;
use zgui::{component, view};

use super::data::MASTER;
use super::db_scale::DbScaleProps;
use super::fader::FaderProps;
use super::gain_reduction::GainReductionProps;
use super::insert_slots::InsertSlotsProps;
use super::level_meter::LevelMeterProps;
use super::master_buttons::MasterButtonsProps;
use super::master_stats::MasterStatsProps;
use super::mixer::Mixer;
use super::route_select::RouteSelectProps;
use super::strip_header::StripHeaderProps;
use super::strip_readouts::StripReadoutsProps;

/// The master bus, pinned to the right of the desk outside the strips' scroll region. It has
/// the same rhythm as a strip, so its fader lines up with theirs; where a strip has sends and
/// pan it shows the loudness and the limiter, and beside its wider meter, the limiter's gain
/// reduction.
#[component]
pub fn MasterSection(mixer: Mixer) -> impl IntoView {
    view! {
        column(class = "mx-master") {
            StripHeader(mixer = mixer, channel = MASTER)
            column(class = "mx-strip__body") {
                RouteSelect(mixer = mixer, channel = MASTER)
                InsertSlots(mixer = mixer, channel = MASTER)
                MasterStats(mixer = mixer)
                row(class = "mx-section mx-section--master") {
                    Fader(mixer = mixer, channel = MASTER)
                    DbScale()
                    LevelMeter(mixer = mixer, channel = MASTER, class = "mx-meter--master")
                    GainReduction(mixer = mixer)
                }
                StripReadouts(mixer = mixer, channel = MASTER)
                MasterButtons(mixer = mixer)
            }
        }
    }
}
