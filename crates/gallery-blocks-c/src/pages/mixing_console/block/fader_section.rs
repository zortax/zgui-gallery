use zgui::prelude::*;
use zgui::{component, view};

use super::db_scale::DbScaleProps;
use super::fader::FaderProps;
use super::level_meter::LevelMeterProps;
use super::mixer::Mixer;

/// The fader, the dB scale and the meter, side by side. The three share one vertical inset, so
/// a level on the scale reads the same on the fader and on the meter.
#[component]
pub fn FaderSection(mixer: Mixer, channel: usize) -> impl IntoView {
    view! {
        row(class = "mx-section") {
            Fader(mixer = mixer, channel = channel)
            DbScale()
            LevelMeter(mixer = mixer, channel = channel)
        }
    }
}
