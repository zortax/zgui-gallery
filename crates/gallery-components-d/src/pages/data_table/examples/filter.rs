use std::rc::Rc;

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[derive(Clone)]
struct Order {
    number: u32,
    customer: &'static str,
    status: &'static str,
    total: u32,
}

const ORDERS: [Order; 8] = [
    Order {
        number: 1042,
        customer: "Acme Corp",
        status: "shipped",
        total: 1_240,
    },
    Order {
        number: 1043,
        customer: "Globex",
        status: "pending",
        total: 310,
    },
    Order {
        number: 1044,
        customer: "Initech",
        status: "cancelled",
        total: 75,
    },
    Order {
        number: 1045,
        customer: "Umbrella",
        status: "shipped",
        total: 4_820,
    },
    Order {
        number: 1046,
        customer: "Hooli",
        status: "pending",
        total: 990,
    },
    Order {
        number: 1047,
        customer: "Acme Corp",
        status: "refunded",
        total: 128,
    },
    Order {
        number: 1048,
        customer: "Stark Industries",
        status: "shipped",
        total: 12_400,
    },
    Order {
        number: 1049,
        customer: "Wayne Enterprises",
        status: "pending",
        total: 2_300,
    },
];

/// `status:pending` matches one column exactly; anything else searches the customer name.
fn matches(order: &Order, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    match query.split_once(':') {
        Some(("status", wanted)) => order.status == wanted.trim(),
        Some((">", amount)) | Some(("over", amount)) => amount
            .trim()
            .parse()
            .is_ok_and(|floor: u32| order.total > floor),
        _ => order.customer.to_lowercase().contains(&query) || order.number.to_string() == query,
    }
}

#[component]
pub fn DataTableFilter() -> impl IntoView {
    install_stylesheet("example-data-table-filter", include_str!("filter.css"));
    let rows = RwSignal::new_local(ORDERS.to_vec());
    let columns = vec![
        Column::new("number", "Order", |o: &Order| format!("#{}", o.number)).sized("100px"),
        Column::new("customer", "Customer", |o: &Order| o.customer.to_owned()),
        Column::new("status", "Status", |o: &Order| o.status.to_owned()).sized("140px"),
        Column::new("total", "Total", |o: &Order| {
            format!("${}", grouped(o.total))
        })
        .aligned(CellAlign::End)
        .sized("120px")
        .sortable_by(|a: &Order, b: &Order| a.total.cmp(&b.total)),
    ];

    view! {
        DataTable(
            rows = rows,
            columns = columns,
            row_id = |o: &Order| o.number.to_string(),
            label = "orders (try status:pending or over:1000)",
            filterable = true,
            row_match = Rc::new(matches) as RowMatch<Order>,
            empty = "No orders match.",
            resizable = false,
            class = "data-table-filter"
        )
    }
}

/// `18420` as `18,420`.
fn grouped(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
