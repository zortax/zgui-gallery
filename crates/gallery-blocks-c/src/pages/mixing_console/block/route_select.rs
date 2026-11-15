use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::FX_RETURN;
use super::mixer::Mixer;
use super::route_options::RouteOptionsProps;

/// Where a track records from, or where the master goes. The FX return is fed by the sends, so
/// its input is fixed and the select is disabled.
#[component]
pub fn RouteSelect(mixer: Mixer, channel: usize) -> impl IntoView {
    let route = mixer.channel(channel).route;
    let value = Binding::controlled(
        Signal::derive_local(move || route.get()),
        move |to: String| mixer.set_route(channel, to),
    );
    let master = Mixer::is_master(channel);
    let what = if master { "output" } else { "input" };
    view! {
        Select(value = value) {
            SelectTrigger(
                size = SelectTriggerSize::Sm,
                label = format!("{} {what}", mixer.track(channel).name),
                disabled = channel == FX_RETURN,
                class = "mx-route"
            ) {
                SelectValue()
            }
            SelectContent(class = "mx-route__list") {
                RouteOptions(master = master)
            }
        }
    }
}
