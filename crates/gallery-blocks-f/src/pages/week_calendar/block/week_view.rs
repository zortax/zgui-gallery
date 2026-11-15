use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::day_canvas::DayCanvasProps;
use super::hour_gutter::HourGutterProps;
use super::keys::on_key;
use super::model::View;
use super::planner::{HOUR, Planner, tracks};
use super::week_head::WeekHeadProps;

/// Where the grid opens: the working day, from just before eight.
const FIRST_HOUR: f32 = 8.0;

/// The week (or one day) as columns of hours. One scroll region holds everything: the day names
/// and the all-day lane stay at its top with `position: sticky`, so they share the hours' width
/// and the scrollbar beside them. The hours always overflow it, so its scrollbar never comes
/// and goes.
#[component]
pub fn WeekView(planner: Planner) -> impl IntoView {
    let port = planner.port;
    // Once the region exists, it is scrolled to eight o'clock. A scroll asked for before the
    // first layout is carried out once there is one.
    let opened = StoredValue::new_local(false);
    let open_at = RenderEffect::new(move |_| {
        if port.get().is_some() && !opened.get_value() {
            opened.set_value(true);
            planner.scroll_to((FIRST_HOUR - 0.25) * HOUR);
        }
    });
    on_cleanup_local(move || drop(open_at));
    // The grid is one stop for Tab, and only while it is the pane on show.
    let active = move || planner.view.get() != View::Month;

    view! {
        scroll(
            node_ref = port,
            class = "wcal-scroll",
            tabindex = move || if active() { Focus::Sequential } else { Focus::Programmatic },
            a11y:role = {Role::Grid},
            a11y:label = "Events",
            a11y:description = "Arrows select an event, Alt and the arrows move it, Enter edits it",
            a11y:active_descendant = move || planner.active_event.id(),
            attr:data-active = move || active().then(|| "true".to_owned()),
            var:--wcal-cols = move || Some(tracks(planner.days().len())),
            var:--wcal-hour = {Some(format!("{HOUR}px"))},
            on:key_down = move |ev| on_key(planner, ev)
        ) {
            column(class = "wcal-sheet") {
                WeekHead(planner = planner)
                row(class = "wcal-body") {
                    HourGutter(planner = planner)
                    DayCanvas(planner = planner)
                }
            }
        }
    }
}
