use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::viewer::Viewer;

/// The response's headers as a table, in the order the server sent them.
#[component]
pub fn ResponseHeaders(viewer: Viewer) -> impl IntoView {
    let rows = move || {
        viewer
            .response
            .with(|r| r.as_ref().map(|r| r.headers.clone()).unwrap_or_default())
            .into_iter()
            .enumerate()
            .collect::<Vec<_>>()
    };

    view! {
        box(class = "apic-table__port") {
            Table(columns = "minmax(12rem, max-content) minmax(0, 1fr)", label = "Response headers", class = "apic-table") {
                TableHeader {
                    TableRow {
                        TableHead {"Name"}
                        TableHead {"Value"}
                    }
                }
                TableBody {
                    for row in move || rows(), key = |r: &(usize, (String, String))| r.clone() {
                        TableRow {
                            TableCell(class = "apic-table__name") {{row.1.0.clone()}}
                            TableCell(class = "apic-table__value") {{row.1.1.clone()}}
                        }
                    }
                }
            }
        }
    }
}
