use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::mixer::Mixer;
use super::plugin::Plugin;

/// The plug-ins the rack can add, in a grid that never changes. When the four slots are full
/// every button is disabled in place.
#[component]
pub fn PluginPicker(mixer: Mixer, channel: usize) -> impl IntoView {
    let full = Signal::derive_local(move || mixer.rack_full(channel));
    let buttons = Plugin::ALL
        .iter()
        .map(|&plugin| {
            view! {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    class = "mx-picker__plugin",
                    disabled = full,
                    a11y:label = format!("Add {}", plugin.name()),
                    on:click = move |_| mixer.add_insert(channel, plugin)
                ) {
                    Lucide(icon = plugin.icon(), size = IconSize::Sm)
                    text {{plugin.name()}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! {
        box(class = "mx-picker") {
            {buttons}
        }
    }
}
