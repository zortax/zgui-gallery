use zgui::prelude::*;
use zgui::{component, view};

use super::planner::{HOUR, Planner};
use super::time::hm;

/// The hours down the left of the grid, and the time now in the accent colour while today is on
/// screen. Each label sits centred on its hour's line; an hour the time now would cover fades.
#[component]
pub fn HourGutter(planner: Planner) -> impl IntoView {
    let now = move || planner.now.get();
    let on_screen = move || planner.days().contains(&now().day);
    let covered = move |hour: u16| {
        let near = (now().minute - f32::from(hour * 60)).abs() < 20.0;
        (near && on_screen()).then(|| "true".to_owned())
    };
    let labels = (1..24u16)
        .map(|hour| {
            view! {
                text(
                    class = "wcal-hour",
                    attr:data-covered = move || covered(hour),
                    style:top = {Some(format!("{}px", f32::from(hour) * HOUR))}
                ) {
                    {hm(hour * 60)}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        box(class = "wcal-gutter") {
            {labels}
            text(
                class = "wcal-gutter__now",
                attr:data-shown = move || on_screen().then(|| "true".to_owned()),
                style:top = move || Some(format!("{}px", now().minute / 60.0 * HOUR))
            ) {
                {move || hm(now().minute as u16)}
            }
        }
    }
}
