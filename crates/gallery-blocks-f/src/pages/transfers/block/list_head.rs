use zgui::prelude::*;
use zgui::{component, view};

use super::client::Client;
use super::ordering::Column;
use super::sort_header::SortHeaderProps;

/// The list's column headers. They are sticky in the same scroller as the rows, so they share
/// its gutter and line up with the rows.
#[component]
pub fn ListHead(client: Client) -> impl IntoView {
    let headers = Column::ALL
        .into_iter()
        .map(|column| view! { SortHeader(client = client, column = column) }.into_view())
        .collect::<Vec<_>>();

    view! {
        row(class = "xfer-thead", a11y:role = {Role::Row}) {
            box(class = "xfer-col xfer-col--toggle", attr:data-column = "toggle") {}
            {headers}
        }
    }
}
