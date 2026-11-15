use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::{component, view};

use super::code_dialog::CodeDialogProps;
use super::history_popover::HistoryPopoverProps;
use super::request_tab::RequestTabProps;
use super::workspace::Workspace;

/// The open requests, one tab each, then the history and the code samples. Every tab has the
/// same width, so opening or closing one never resizes the others; the tabs that do not fit run
/// on past the end of the strip, which the wheel scrolls sideways and which scrolls the active
/// tab into view. The two buttons keep their places at the end.
#[component]
pub fn RequestTabs(ws: Workspace) -> impl IntoView {
    let strip = NodeRef::new();
    let wheel = move |ev: &mut EventCx<'_, events::Wheel>| {
        let (x, y) = match ev.delta {
            ScrollDelta::Lines { x, y } => (x * 40.0, y * 40.0),
            ScrollDelta::Pixels(size) => (size.width.0, size.height.0),
            _ => return,
        };
        let at = strip.scroll_position();
        if at.content_size.width.0 <= at.scrollport.width.0 {
            return;
        }
        let by = if x != 0.0 { x } else { y } * strip.scale();
        strip.scroll_to(
            ScrollTarget::By(Point::new(DevicePx(by), DevicePx(0.0))),
            ScrollBehavior::Instant,
        );
        ev.prevent_default();
    };

    view! {
        row(class = "apic-tabs") {
            row(
                node_ref = strip,
                class = "apic-tabs__list",
                a11y:role = {Role::TabList},
                a11y:label = "Open requests",
                on:wheel = wheel
            ) {
                for id in move || ws.open.get(), key = |id: &u32| *id {
                    RequestTab(ws = ws, id = id)
                }
            }
            row(class = "apic-tabs__tools") {
                HistoryPopover(ws = ws)
                CodeDialog(ws = ws)
            }
        }
    }
}
