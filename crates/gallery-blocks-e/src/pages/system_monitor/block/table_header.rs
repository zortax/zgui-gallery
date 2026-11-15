use zgui::prelude::*;
use zgui::{component, view};

use super::columns::Column;
use super::monitor::Monitor;
use super::sort_header::SortHeaderProps;

/// The header's height, in CSS pixels, as `block.css` sets it.
pub const HEADER_HEIGHT: f32 = 32.0;

/// One sortable header per column.
#[component]
pub fn TableHeader(monitor: Monitor) -> impl IntoView {
    let headers = Column::ALL
        .into_iter()
        .map(|column| view! { SortHeader(monitor = monitor, column = column) }.into_view())
        .collect::<Vec<_>>();

    view! {
        row(class = "sysmon-thead", a11y:role = {Role::Row}) {
            {headers}
        }
    }
}
