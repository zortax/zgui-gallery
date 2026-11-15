use zgui::prelude::*;
use zgui::{component, view};

use super::capture::capture;
use super::format::{duration, grouped};
use super::session::Session;
use super::strip_plot::StripPlotProps;

/// The strip of frame times over the whole capture, with its legend and what is picked.
#[component]
pub fn FrameStrip(session: Session) -> impl IntoView {
    let picked = move || {
        let frames = &capture().frames;
        let Some((first, last)) = session.picking.get().or(session.frames.get()) else {
            return format!("All {} frames", grouped(frames.len()));
        };
        let time = frames[last].end - frames[first].start;
        if first == last {
            format!("Frame {first} · {}", duration(time))
        } else {
            format!(
                "Frames {first}–{last} · {} frames · {}",
                last - first + 1,
                duration(time)
            )
        }
    };

    view! {
        column(class = "prof-strip") {
            row(class = "prof-strip__head") {
                text(class = "prof-strip__title") {"Frame times"}
                row(class = "prof-legend") {
                    box(class = "prof-legend__swatch", attr:data-kind = "fast")
                    text {"Under 8.3 ms"}
                    box(class = "prof-legend__swatch", attr:data-kind = "late")
                    text {"Under 16.7 ms"}
                    box(class = "prof-legend__swatch", attr:data-kind = "slow")
                    text {"Over budget"}
                }
                spacer()
                text(class = "prof-strip__picked") {{move || picked()}}
            }
            StripPlot(session = session)
        }
    }
}
