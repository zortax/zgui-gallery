use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[derive(Clone)]
struct Payment {
    id: String,
    status: &'static str,
    email: String,
    cents: u64,
}

/// Twenty-four payments, the same every time.
fn payments() -> Vec<Payment> {
    const NAMES: [&str; 8] = [
        "ken",
        "abe",
        "monserrat",
        "silas",
        "carmella",
        "jason",
        "ava",
        "noah",
    ];
    const DOMAINS: [&str; 3] = ["example.com", "gmail.com", "hotmail.com"];
    const STATUSES: [&str; 4] = ["success", "processing", "failed", "pending"];
    (0..24_u64)
        .map(|n| Payment {
            id: format!("pay_{:05}", 3000 + n * 37),
            status: STATUSES[(n * 7 % 4) as usize],
            email: format!(
                "{}{}@{}",
                NAMES[(n % 8) as usize],
                n,
                DOMAINS[(n % 3) as usize]
            ),
            cents: 1_000 + (n * 7_919 % 90_000),
        })
        .collect()
}

#[component]
pub fn DataTableDemo() -> impl IntoView {
    install_stylesheet("example-data-table-demo", include_str!("demo.css"));
    let rows = RwSignal::new_local(payments());
    let columns = vec![
        Column::new("status", "Status", |p: &Payment| p.status.to_owned())
            .sized("140px")
            .sortable_by(|a: &Payment, b: &Payment| a.status.cmp(b.status)),
        Column::new("email", "Email", |p: &Payment| p.email.clone())
            .sortable_by(|a: &Payment, b: &Payment| a.email.cmp(&b.email)),
        // Sorted by the number, not the text, so $1,000 comes after $2.
        Column::new("amount", "Amount", |p: &Payment| {
            format!("${}.{:02}", p.cents / 100, p.cents % 100)
        })
        .aligned(CellAlign::End)
        .sized("140px")
        .sortable_by(|a: &Payment, b: &Payment| a.cents.cmp(&b.cents)),
    ];

    view! {
        DataTable(
            rows = rows,
            columns = columns,
            row_id = |p: &Payment| p.id.clone(),
            label = "payments",
            selectable = true,
            filterable = true,
            page_size = 5_usize,
            class = "data-table-demo"
        )
    }
}
