use zgui::prelude::*;
use zgui::{component, view};

use super::response::{bytes, millis};
use super::viewer::Viewer;

/// Where the time went: one bar per phase, each starting where the one before it ended, drawn
/// with plain boxes placed in percentages of the whole exchange.
#[component]
pub fn Timeline(viewer: Viewer) -> impl IntoView {
    let response = viewer.response;
    let timing = move || response.with(|r| r.as_ref().map(|r| r.timing).unwrap_or_default());
    let phases = (0..6)
        .map(|i| {
            let geometry = move || {
                let t = timing();
                let total = t.total().max(0.001);
                let phases = t.phases();
                let start: f32 = phases[..i].iter().map(|p| p.1).sum();
                (
                    start / total * 100.0,
                    phases[i].1 / total * 100.0,
                    phases[i].1,
                )
            };
            let name = move || timing().phases()[i].0;
            let left = move || Some(format!("{:.2}%", geometry().0));
            let width = move || Some(format!("{:.2}%", geometry().1));
            let ms = move || {
                let ms = geometry().2;
                if ms == 0.0 {
                    "—".to_owned()
                } else {
                    format!("{ms:.1} ms")
                }
            };
            view! {
                row(class = "apic-wf", attr:data-phase = i.to_string()) {
                    text(class = "apic-wf__name") {{name}}
                    box(class = "apic-wf__track") {
                        box(class = "apic-wf__bar", style:left = left, style:width = width)
                    }
                    text(class = "apic-wf__ms") {{ms}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let detail = move |pick: fn(&super::response::Response) -> String| {
        move || response.with(|r| r.as_deref().map(pick).unwrap_or_else(|| "—".into()))
    };

    view! {
        column(class = "apic-timeline") {
            row(class = "apic-wf apic-wf--total") {
                text(class = "apic-wf__name") {"Total"}
                box(class = "apic-wf__scale") {
                    text {"0"}
                    text {{move || millis(timing().total().round() as u32)}}
                }
                text(class = "apic-wf__ms") {{move || format!("{:.1} ms", timing().total())}}
            }
            {phases}
            column(class = "apic-conn") {
                row(class = "apic-conn__row") {
                    text(class = "apic-conn__key") {"Remote address"}
                    text(class = "apic-conn__value") {{detail(|r| r.remote.clone())}}
                }
                row(class = "apic-conn__row") {
                    text(class = "apic-conn__key") {"Protocol"}
                    text(class = "apic-conn__value") {{detail(|r| format!("{}{}", r.protocol, if r.reused { " · connection reused" } else { " · new connection" }))}}
                }
                row(class = "apic-conn__row") {
                    text(class = "apic-conn__key") {"TLS"}
                    text(class = "apic-conn__value") {{detail(|r| r.tls.unwrap_or("none").to_owned())}}
                }
                row(class = "apic-conn__row") {
                    text(class = "apic-conn__key") {"Response size"}
                    text(class = "apic-conn__value") {{detail(|r| format!("{} body · {} headers", bytes(r.size()), r.headers.len()))}}
                }
            }
        }
    }
}
