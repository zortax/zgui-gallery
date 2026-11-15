use zgui::prelude::*;
use zgui::{component, view};

use super::data::{FUNCS, FuncId};
use super::format::{grouped, millis, percent};
use super::session::Session;

/// The height of one row, in CSS pixels; rows are placed at multiples of it.
pub const ROW: f64 = 26.0;

/// One function's row. Clicking it outlines the function's spans in the timeline.
#[component]
pub fn StatsRow(session: Session, func: FuncId, self_total: Memo<f64>) -> impl IntoView {
    let info = &FUNCS[usize::from(func)];
    let row = Memo::new(move |_| session.stats.with(|rows| rows[usize::from(func)]));
    let index = move || {
        session
            .order
            .with(|order| order.iter().position(|f| *f == func).unwrap_or(0))
    };
    let ran = move || row.get().count > 0;
    let number = move |value: fn(&super::stats::FuncStats) -> String| {
        move || {
            if ran() {
                value(&row.get())
            } else {
                "—".to_owned()
            }
        }
    };
    let share = move || row.get().self_time / self_total.get().max(1.0);
    let on = |yes: bool| yes.then(|| "true".to_owned());

    view! {
        row(
            class = "prof-srow prof-stats__grid",
            a11y:role = {Role::Row},
            attr:data-focus = move || on(session.focus.get() == Some(func)),
            attr:data-idle = move || on(!ran()),
            attr:data-dim = move || on(session.dimmed(func)),
            style:transform = move || Some(format!("translateY({}px)", index() as f64 * ROW)),
            on:click = move |_| session.toggle_focus(func)
        ) {
            row(class = "prof-scell prof-scell--name") {
                box(class = "prof-swatch", attr:data-stage = info.stage.key())
                text(class = "prof-scell__name") {{info.name}}
                text(class = "prof-scell__source") {{info.source}}
            }
            text(class = "prof-scell prof-scell--num") {{number(|r| grouped(r.count))}}
            text(class = "prof-scell prof-scell--num") {{number(|r| millis(r.total))}}
            text(class = "prof-scell prof-scell--num prof-scell--self") {{number(|r| millis(r.self_time))}}
            text(class = "prof-scell prof-scell--num") {{number(|r| millis(r.mean()))}}
            text(class = "prof-scell prof-scell--num") {{number(|r| millis(r.max))}}
            row(class = "prof-scell prof-scell--share") {
                box(class = "prof-share") {
                    box(
                        class = "prof-share__fill",
                        attr:data-stage = info.stage.key(),
                        style:width = move || Some(format!("{:.1}%", share() * 100.0))
                    )
                }
                text(class = "prof-share__text") {{move || percent(share(), 1.0)}}
            }
        }
    }
}
