use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::rgb::Rgb;
use super::studio::Studio;

const NAMES: [&str; 3] = ["Red", "Green", "Blue"];

/// One channel of a palette entry: its letter, a slider from 0 to 255 and the value in a slot
/// of fixed width.
#[component]
pub fn ChannelRow(studio: Studio, ink: u8, rgb: Memo<Rgb>, channel: usize) -> impl IntoView {
    let value = Binding::controlled(
        Signal::derive_local(move || f64::from(rgb.get().channels()[channel])),
        move |v: f64| {
            let mut channels = rgb.get_untracked().channels();
            channels[channel] = v.round().clamp(0.0, 255.0) as u8;
            studio.set_colour(ink, Rgb::from_channels(channels));
        },
    );
    view! {
        row(class = "ps-channel", attr:data-channel = NAMES[channel].to_lowercase()) {
            text(class = "ps-channel__letter") {{&NAMES[channel][..1]}}
            Slider(value = value, min = 0.0, max = 255.0, step = 1.0, label = NAMES[channel], class = "ps-channel__slider")
            text(class = "ps-channel__value") {{move || format!("{:03}", rgb.get().channels()[channel])}}
        }
    }
}
