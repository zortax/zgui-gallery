use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::PRODUCT;
use super::knob::KnobProps;
use super::mod_matrix::ModMatrixProps;
use super::output_meter::OutputMeterProps;
use super::param::Param;
use super::preset_browser::PresetBrowserProps;
use super::synth::Synth;

/// The plug-in's top bar: its name, the preset browser and the modulation matrix, then the
/// output meter and the master volume.
#[component]
pub fn HeaderBar(synth: Synth) -> impl IntoView {
    view! {
        row(class = "syn-header") {
            row(class = "syn-brand") {
                box(class = "syn-brand__logo") {
                    Lucide(icon = lucide::AUDIO_WAVEFORM, size = IconSize::Sm)
                }
                text(class = "syn-brand__name") {{PRODUCT}}
            }
            PresetBrowser(synth = synth)
            ModMatrix(synth = synth)
            spacer(class = "syn-header__spacer")
            OutputMeter(synth = synth)
            Knob(synth = synth, param = Param::Master, inline = true, class = "syn-master")
        }
    }
}
