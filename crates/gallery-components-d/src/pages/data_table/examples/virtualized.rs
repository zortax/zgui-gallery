use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[derive(Clone)]
struct Event {
    id: u32,
    level: &'static str,
    service: &'static str,
    latency_ms: u32,
}

/// Ten thousand log events, generated once.
fn events() -> Vec<Event> {
    const LEVELS: [&str; 4] = ["info", "info", "warn", "error"];
    const SERVICES: [&str; 5] = ["api", "auth", "billing", "search", "worker"];
    (0..10_000)
        .map(|n: u32| Event {
            id: n,
            level: LEVELS[(n.wrapping_mul(2_654_435_761) >> 30) as usize],
            service: SERVICES[(n % 5) as usize],
            latency_ms: 5 + n.wrapping_mul(7_919) % 900,
        })
        .collect()
}

#[component]
pub fn DataTableVirtualized() -> impl IntoView {
    install_stylesheet(
        "example-data-table-virtualized",
        include_str!("virtualized.css"),
    );
    let rows = RwSignal::new_local(events());
    let columns = vec![
        Column::new("id", "Event", |e: &Event| format!("evt_{:05}", e.id))
            .sized("140px")
            .sortable_by(|a: &Event, b: &Event| a.id.cmp(&b.id)),
        Column::new("level", "Level", |e: &Event| e.level.to_owned())
            .sized("120px")
            .sortable_by(|a: &Event, b: &Event| a.level.cmp(b.level)),
        Column::new("service", "Service", |e: &Event| e.service.to_owned())
            .sortable_by(|a: &Event, b: &Event| a.service.cmp(b.service)),
        Column::new("latency", "Latency", |e: &Event| {
            format!("{} ms", e.latency_ms)
        })
        .aligned(CellAlign::End)
        .sized("120px")
        .sortable_by(|a: &Event, b: &Event| a.latency_ms.cmp(&b.latency_ms)),
    ];

    view! {
        // Only the rows in view are built. row_size must match the rendered row height.
        DataTable(
            rows = rows,
            columns = columns,
            row_id = |e: &Event| e.id.to_string(),
            label = "events",
            filterable = true,
            selectable = true,
            virtualized = true,
            row_size = 40.0,
            body_height = 360.0,
            class = "data-table-virtual"
        )
    }
}
