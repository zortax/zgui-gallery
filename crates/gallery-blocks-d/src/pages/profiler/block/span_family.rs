use zgui::prelude::*;
use zgui::{component, view};

use super::capture::capture;
use super::data::FUNCS;
use super::format::{duration, percent};
use super::session::Session;

/// How many calls each list has room for. The lists always have this many rows, filled or
/// blank, so selecting another span changes text and never the pane's height.
const STACK_ROWS: usize = 4;
const CALL_ROWS: usize = 5;

/// The selected span's call stack and the calls it made, longest first. Clicking either selects
/// that span instead.
#[component]
pub fn SpanFamily(session: Session) -> impl IntoView {
    let stack = Memo::new(move |_| {
        session
            .selected
            .get()
            .map(|id| capture().stack(id))
            .unwrap_or_default()
    });
    let calls = Memo::new(move |_| {
        let Some(id) = session.selected.get() else {
            return Vec::new();
        };
        let mut calls = capture().children[id as usize].clone();
        calls.sort_by(|a, b| {
            capture()
                .span(*b)
                .duration()
                .total_cmp(&capture().span(*a).duration())
        });
        calls
    });
    let more = move || {
        let n = calls.with(Vec::len);
        if n > CALL_ROWS {
            format!("and {} more", n - CALL_ROWS)
        } else {
            String::new()
        }
    };
    let stack_rows = (0..STACK_ROWS)
        .map(|slot| {
            view! { FamilyRow(session = session, list = stack, index = slot, indent = true) }
                .into_view()
        })
        .collect::<Vec<_>>();
    let call_rows = (0..CALL_ROWS)
        .map(|slot| {
            view! { FamilyRow(session = session, list = calls, index = slot, indent = false) }
                .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        row(class = "prof-family") {
            column(class = "prof-family__list") {
                text(class = "prof-family__head") {"Call stack"}
                {stack_rows}
            }
            column(class = "prof-family__list") {
                row(class = "prof-family__head") {
                    text {"Calls"}
                    text(class = "prof-family__more") {{move || more()}}
                }
                {call_rows}
            }
        }
    }
}

/// One slot of a list: a call's name, its time and its share. A call in the stack is measured
/// against the outermost call, a call the span made against the span.
#[component]
fn FamilyRow(session: Session, list: Memo<Vec<u32>>, index: usize, indent: bool) -> impl IntoView {
    let id = move || list.with(|ids| ids.get(index).copied());
    let span = move || id().map(|id| *capture().span(id));
    let whole = move || {
        let base = if indent {
            list.with(|ids| ids.first().copied())
        } else {
            session.selected.get()
        };
        base.map_or(1.0, |id| capture().span(id).duration())
    };
    let on = |yes: bool| yes.then(|| "true".to_owned());

    view! {
        row(
            class = "prof-family__row",
            attr:data-filled = move || on(id().is_some()),
            attr:data-current = move || on(id().is_some() && id() == session.selected.get()),
            style:padding-left = move || indent.then(|| format!("{}px", 8 + index * 12)),
            on:click = move |_| {
                if let Some(id) = id()
                    && Some(id) != session.selected.get_untracked()
                {
                    session.select(Some(id));
                }
            }
        ) {
            box(class = "prof-swatch", attr:data-stage = move || span().map(|s| FUNCS[usize::from(s.func)].stage.key().to_owned()))
            text(class = "prof-family__name") {{move || span().map(|s| FUNCS[usize::from(s.func)].name).unwrap_or_default()}}
            text(class = "prof-family__time") {{move || span().map(|s| duration(s.duration())).unwrap_or_default()}}
            text(class = "prof-family__share") {{move || span().map(|s| percent(s.duration(), whole())).unwrap_or_default()}}
        }
    }
}
