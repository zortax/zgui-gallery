use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::channel::Channel;
use super::channel_row::ChannelRowProps;
use super::lab::Lab;
use super::paint::Format;
use super::tool_button::ToolButtonProps;

/// A colour model's channels under a line that reads out the whole colour in it. Models with
/// a CSS notation can copy it from there.
#[component]
pub fn ChannelGroup(
    lab: Lab,
    channels: [Channel; 3],
    #[prop(optional)] format: Option<Format>,
) -> impl IntoView {
    let readout = move || match format {
        Some(format) => lab.paint.get().format(format),
        None => {
            let hsv = lab.paint.get().hsv;
            format!("{:.0}° {:.0}% {:.0}%", hsv.h, hsv.s * 100.0, hsv.v * 100.0)
        }
    };
    let copy = format.map(|format| {
        let label = match format {
            Format::Rgb => "Copy rgb()",
            _ => "Copy oklch()",
        };
        view! {
            ToolButton(
                icon = lucide::COPY,
                label = label,
                on:click = move |_| lab.copy(lab.paint.get_untracked(), format)
            )
        }
        .into_view()
    });
    let rows = channels
        .into_iter()
        .map(|channel| view! { ChannelRow(lab = lab, channel = channel) }.into_view())
        .collect::<Vec<_>>();

    view! {
        column(class = "lab-group") {
            row(class = "lab-group__head") {
                text(class = "lab-group__readout") {{move || readout()}}
                {copy}
            }
            {rows}
        }
    }
}
