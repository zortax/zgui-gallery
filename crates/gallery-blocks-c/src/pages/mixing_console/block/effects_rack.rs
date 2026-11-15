use zgui::prelude::*;
use zgui::{component, view};

use super::data::SLOTS;
use super::mixer::Mixer;
use super::plugin::Insert;
use super::plugin_picker::PluginPickerProps;
use super::rack_row::{ROW, RackRowProps};

/// The effects rack of one channel, inside its popover: the chain from top to bottom, then the
/// plug-ins that can be added.
///
/// The chain has a fixed height of four slots. The empty slots are drawn underneath, and each
/// plug-in's row is keyed by its id and placed over its slot with `transform: translateY`, so
/// moving one up or down, or taking one out, slides the rows rather than relaying them out.
#[component]
pub fn EffectsRack(mixer: Mixer, channel: usize) -> impl IntoView {
    let track = mixer.track(channel);
    let used = move || mixer.channel(channel).inserts.with(Vec::len);
    let count = move || format!("{} of {SLOTS}", used());
    let empties = (0..SLOTS)
        .map(|slot| {
            view! {
                row(
                    class = "mx-rack__empty",
                    // A slot with a plug-in in it hides its placeholder, which would show
                    // through a translucent row.
                    attr:data-filled = move || (slot < used()).then(|| "true".to_owned()),
                    style:transform = format!("translateY({}px)", slot as f64 * ROW)
                ) {
                    text(class = "mx-rack__empty-number") {{format!("{}", slot + 1)}}
                    text(class = "mx-rack__empty-label") {"Empty slot"}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "mx-rack__panel") {
            row(class = "mx-rack__head") {
                box(class = "mx-rack__swatch", style:background-color = track.color)
                column(class = "mx-rack__heading") {
                    text(class = "mx-rack__title") {{format!("{} inserts", track.name)}}
                    text(class = "mx-rack__hint") {"Signal flows from top to bottom"}
                }
                text(class = "mx-rack__count") {{move || count()}}
            }
            box(class = "mx-rack__chain") {
                {empties}
                for insert in move || mixer.inserts(channel), key = |insert: &Insert| insert.id {
                    RackRow(mixer = mixer, channel = channel, id = insert.id)
                }
            }
            text(class = "mx-rack__label") {"Add plug-in"}
            PluginPicker(mixer = mixer, channel = channel)
        }
    }
}
