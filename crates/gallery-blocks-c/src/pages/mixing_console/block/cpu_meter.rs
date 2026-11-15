use zgui::prelude::*;
use zgui::{component, view};

use super::mixer::Mixer;

/// The processor load, as a percentage in a three-figure slot over a thin bar, both turning
/// amber above 70%. The bar spans the figures and fills with `transform: scaleX`, so it takes
/// no room of its own and lays nothing out. The engine changes the load a few times a second,
/// so it can be read.
#[component]
pub fn CpuMeter(mixer: Mixer) -> impl IntoView {
    let cpu = mixer.transport.cpu;
    let fill = move || {
        Some(format!(
            "scaleX({:.3})",
            (cpu.get() / 100.0).clamp(0.0, 1.0)
        ))
    };
    view! {
        column(
            class = "mx-cpu",
            attr:data-high = move || (cpu.get() >= 70.0).then(|| "true".to_owned()),
            a11y:role = {Role::Status},
            a11y:label = "Processor load"
        ) {
            row(class = "mx-cpu__figures") {
                text(class = "mx-cpu__label") {"CPU"}
                text(class = "mx-cpu__value") {{move || format!("{:.0}%", cpu.get())}}
            }
            box(class = "mx-cpu__track", a11y:hidden = true) {
                box(class = "mx-cpu__fill", style:transform = fill)
            }
        }
    }
}
