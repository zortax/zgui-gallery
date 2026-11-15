use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::console::Console;
use super::data::{HOST, UPTIME_US};
use super::search_field::SearchFieldProps;
use super::stream_toggle::StreamToggleProps;
use super::time_range::TimeRangeProps;

/// The journal being read, the stream switch, how far back to look, and search.
#[component]
pub fn Toolbar(console: Console) -> impl IntoView {
    view! {
        row(class = "logcon-toolbar") {
            row(class = "logcon-brand") {
                box(class = "logcon-brand__icon") { Lucide(icon = lucide::SCROLL_TEXT) }
                column(class = "logcon-brand__text") {
                    text(class = "logcon-brand__name") {"System journal"}
                    text(class = "logcon-brand__host") {{format!("{HOST} · up {}h {:02}m", UPTIME_US / 3_600_000_000, UPTIME_US / 60_000_000 % 60)}}
                }
            }
            Separator(orientation = SeparatorOrientation::Vertical, class = "logcon-toolbar__rule")
            StreamToggle(console = console)
            spacer()
            TimeRange(console = console)
            SearchField(console = console)
        }
    }
}
