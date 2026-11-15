use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Order, money, orders, short_date};

/// The latest orders: searchable, sortable by any column and paged five at a time.
#[component]
pub fn RecentOrders() -> impl IntoView {
    let rows = RwSignal::new_local(orders());
    let columns = vec![
        Column::new("id", "Order", |order: &Order| order.id.to_owned())
            .sized("110px")
            .sortable_by(|a: &Order, b: &Order| a.id.cmp(b.id)),
        Column::new("customer", "Customer", |order: &Order| {
            format!("{} · {}", order.customer, order.email)
        })
        .sized("minmax(0, 2fr)")
        .sortable_by(|a: &Order, b: &Order| a.customer.cmp(b.customer)),
        Column::new("status", "Status", |order: &Order| order.status.to_owned())
            .sized("110px")
            .sortable_by(|a: &Order, b: &Order| a.status.cmp(b.status)),
        Column::new("date", "Date", |order: &Order| short_date(order.date))
            .sized("100px")
            .sortable_by(|a: &Order, b: &Order| a.date.cmp(&b.date)),
        Column::new("amount", "Amount", |order: &Order| money(order.cents))
            .sized("120px")
            .aligned(CellAlign::End)
            .sortable_by(|a: &Order, b: &Order| a.cents.cmp(&b.cents)),
    ];

    view! {
        Card(class = "dash-orders") {
            CardHeader {
                CardTitle {"Recent orders"}
                CardDescription {"The last 12 orders across every storefront."}
            }
            CardContent {
                DataTable(
                    rows = rows,
                    columns = columns,
                    row_id = |order: &Order| order.id.to_owned(),
                    label = "orders",
                    filterable = true,
                    selectable = true,
                    resizable = false,
                    page_size = 5_usize
                )
            }
        }
    }
}
