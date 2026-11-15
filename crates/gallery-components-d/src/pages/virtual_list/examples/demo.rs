use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const ROWS: usize = 100_000;

/// One log line, computed from its index: nothing is stored for the 100,000 rows.
fn line(index: usize) -> (String, &'static str, &'static str) {
    const LEVELS: [&str; 8] = [
        "INFO", "INFO", "INFO", "DEBUG", "INFO", "WARN", "INFO", "ERROR",
    ];
    const MESSAGES: [&str; 6] = [
        "GET /api/orders 200",
        "cache miss for session",
        "POST /api/checkout 201",
        "retrying upstream request",
        "worker picked up job",
        "connection reset by peer",
    ];
    let seconds = index * 7;
    let time = format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    );
    (time, LEVELS[index * 31 % 8], MESSAGES[index * 17 % 6])
}

#[component]
pub fn VirtualListDemo() -> impl IntoView {
    install_stylesheet("example-virtual-list-demo", include_str!("demo.css"));

    view! {
        column(class = "virtual-demo") {
            VirtualList(
                count = ROWS,
                row_size = 28.0,
                label = "Server log",
                class = "virtual-demo__list",
                row = move |index: usize| {
                    let (time, level, message) = line(index);
                    view! {
                        row(class = "virtual-demo__row") {
                            text(class = "virtual-demo__index") {{(index + 1).to_string()}}
                            text(class = "virtual-demo__time") {{time}}
                            text(class = "virtual-demo__level", attr:data-level = level) {{level}}
                            text {{message}}
                        }
                    }
                }
            )
            text(class = "virtual-demo__note") {
                "100,000 rows; only the couple of dozen in view are built."
            }
        }
    }
}
