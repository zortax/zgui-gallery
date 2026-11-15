//! The Week Calendar block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::week_calendar::WeekCalendarProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/week_calendar.rs",
    "block/planner.rs",
    "block/gesture.rs",
    "block/edge_scroll.rs",
    "block/edit.rs",
    "block/keys.rs",
    "block/walk.rs",
    "block/active_item.rs",
    "block/layout.rs",
    "block/sidebar.rs",
    "block/mini_month.rs",
    "block/calendar_list.rs",
    "block/header.rs",
    "block/week_view.rs",
    "block/week_head.rs",
    "block/all_day_lane.rs",
    "block/more_chip.rs",
    "block/hour_gutter.rs",
    "block/day_canvas.rs",
    "block/day_columns.rs",
    "block/event_chip.rs",
    "block/ghost.rs",
    "block/now_line.rs",
    "block/selection_frame.rs",
    "block/event_editor.rs",
    "block/editor_form.rs",
    "block/editor_when.rs",
    "block/month_view.rs",
    "block/month_cell.rs",
    "block/model.rs",
    "block/clock.rs",
    "block/time.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Week Calendar",
            lead = "A week view: drag to create, move or resize events, edit them in a popover and \
                    undo with Ctrl+Z. Overlapping events share their hour side by side.",
            trail = vec!["Blocks", "Productivity"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                WeekCalendar()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "calendar") {"Calendar"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "checkbox") {"Checkbox"}
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "textarea") {"Textarea"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "button") {"Button"}
                }
            }
        }
    }
}
