use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::counter::CounterProps;
use super::cpu_meter::CpuMeterProps;
use super::data::SESSION;
use super::mixer::Mixer;
use super::tempo_field::TempoFieldProps;
use super::transport_buttons::TransportButtonsProps;

/// The bar along the top: the session, the transport, the position counter, the tempo, the
/// processor load and the button that clears every meter's peaks and clips. The session's name
/// takes the slack and ellipsizes when a theme's type is large.
#[component]
pub fn TransportBar(mixer: Mixer) -> impl IntoView {
    view! {
        row(class = "mx-transport") {
            row(class = "mx-transport__brand") {
                box(class = "mx-transport__logo") {
                    Lucide(icon = lucide::AUDIO_LINES, size = IconSize::Sm)
                }
                column(class = "mx-transport__titles") {
                    text(class = "mx-transport__title") {{SESSION}}
                    text(class = "mx-transport__session") {"Mix · 9 tracks"}
                }
            }
            box(class = "mx-transport__divider")
            TransportButtons(mixer = mixer)
            box(class = "mx-transport__divider")
            Counter(mixer = mixer)
            TempoField(mixer = mixer)
            spacer(class = "mx-transport__spacer")
            CpuMeter(mixer = mixer)
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "mx-transport__reset",
                        a11y:label = "Reset meters",
                        on:click = move |_| mixer.reset_meters()
                    ) {
                        Lucide(icon = lucide::TIMER_RESET, size = IconSize::Sm)
                    }
                }
                TooltipContent {"Reset meters (Ctrl+Backspace)"}
            }
        }
    }
}
