use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const INVOICES: [(&str, &str, &str, &str); 7] = [
    ("INV001", "Paid", "Credit card", "$250.00"),
    ("INV002", "Pending", "PayPal", "$150.00"),
    ("INV003", "Unpaid", "Bank transfer", "$350.00"),
    ("INV004", "Paid", "Credit card", "$450.00"),
    ("INV005", "Paid", "PayPal", "$550.00"),
    ("INV006", "Pending", "Bank transfer", "$200.00"),
    ("INV007", "Unpaid", "Credit card", "$300.00"),
];

#[component]
pub fn TableDemo() -> impl IntoView {
    install_stylesheet("example-table-demo", include_str!("demo.css"));

    view! {
        column(class = "table-demo") {
            // One grid track per column: the same widths all the way down.
            Table(columns = "100px 1fr 1fr 120px", label = "Invoices") {
                TableCaption {"A list of your recent invoices."}
                TableHeader {
                    TableRow {
                        TableHead(index = 0_usize) {"Invoice"}
                        TableHead(index = 1_usize) {"Status"}
                        TableHead(index = 2_usize) {"Method"}
                        TableHead(index = 3_usize, align = CellAlign::End) {"Amount"}
                    }
                }
                TableBody {
                    {INVOICES
                        .into_iter()
                        .enumerate()
                        .map(|(row, (invoice, status, method, amount))| view! {
                            TableRow(index = row) {
                                TableCell(index = 0_usize, header = true) {
                                    text(class = "table-demo__invoice") {{invoice}}
                                }
                                TableCell(index = 1_usize) {{status}}
                                TableCell(index = 2_usize) {{method}}
                                TableCell(index = 3_usize, align = CellAlign::End) {{amount}}
                            }
                        }.into_view())
                        .collect::<Vec<_>>()}
                }
                TableFooter {
                    TableRow {
                        TableCell(index = 0_usize) {"Total"}
                        TableCell(index = 1_usize) {""}
                        TableCell(index = 2_usize) {""}
                        TableCell(index = 3_usize, align = CellAlign::End) {"$2,250.00"}
                    }
                }
            }
        }
    }
}
