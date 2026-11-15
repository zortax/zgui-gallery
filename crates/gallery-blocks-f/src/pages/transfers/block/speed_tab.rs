use std::collections::VecDeque;

use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::client::Client;
use super::format;
use super::readout::ReadoutProps;
use super::trace::TraceProps;
use super::transfer::Transfer;

/// The selected transfer's download and upload over the last minute, on one scale that steps
/// in powers of two, so it changes rarely and the two stay comparable. Gridlines and labels
/// are elements; a canvas draws no text.
#[component]
pub fn SpeedTab(client: Client) -> impl IntoView {
    let history = move |pick: fn(&Transfer) -> &VecDeque<f64>| {
        Memo::new(move |_| -> Vec<f64> {
            client
                .with_selected(|t| pick(t).iter().copied().collect())
                .unwrap_or_default()
        })
    };
    let downs = history(|t| &t.downs);
    let ups = history(|t| &t.ups);
    let ceiling = Memo::new(move |_| {
        let peak = downs.with(|d| ups.with(|u| d.iter().chain(u).copied().fold(0.0, f64::max)));
        let mut scale = 64.0 * 1024.0;
        while scale < peak {
            scale *= 2.0;
        }
        scale
    });
    let phase = Signal::derive_local(move || client.swarm.with(|s| s.tick % 2 == 0));
    // With nothing selected the readouts say so, in the same places.
    let now = move |series: Memo<Vec<f64>>| {
        Signal::derive_local(move || {
            series.with(|v| {
                v.last()
                    .map_or_else(|| "—".to_owned(), |r| format::rate_text(*r))
            })
        })
    };
    let average = move |series: Memo<Vec<f64>>| {
        Signal::derive_local(move || {
            series.with(|v| {
                if v.is_empty() {
                    return "No transfer selected".to_owned();
                }
                let mean = v.iter().fold(0.0, |sum, r| sum + r) / v.len() as f64;
                format!("{} average", format::rate_text(mean))
            })
        })
    };

    view! {
        row(class = "xfer-speed") {
            box(class = "xfer-graph") {
                column(class = "xfer-graph__grid") {
                    box(class = "xfer-graph__line")
                    box(class = "xfer-graph__line")
                    box(class = "xfer-graph__line")
                    box(class = "xfer-graph__line")
                }
                box(class = "xfer-graph__traces") {
                    Trace(values = downs, ceiling = ceiling, tone = "down", phase = phase)
                    Trace(values = ups, ceiling = ceiling, tone = "up", phase = phase)
                }
                text(class = "xfer-graph__ceiling") {{move || format::limit(ceiling.get() / 1024.0)}}
                text(class = "xfer-graph__span") {"60 s"}
            }
            column(class = "xfer-speed__legend") {
                Readout(tone = "down", label = "Download", value = now(downs), detail = average(downs))
                Readout(tone = "up", label = "Upload", value = now(ups), detail = average(ups))
            }
        }
    }
}
