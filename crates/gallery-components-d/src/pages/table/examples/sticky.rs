use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CITIES: [(&str, &str, &str); 16] = [
    ("Tokyo", "Japan", "37,194,000"),
    ("Delhi", "India", "32,941,000"),
    ("Shanghai", "China", "29,210,000"),
    ("Dhaka", "Bangladesh", "23,210,000"),
    ("São Paulo", "Brazil", "22,620,000"),
    ("Mexico City", "Mexico", "22,281,000"),
    ("Cairo", "Egypt", "22,183,000"),
    ("Beijing", "China", "21,766,000"),
    ("Mumbai", "India", "21,297,000"),
    ("Osaka", "Japan", "19,013,000"),
    ("Chongqing", "China", "17,341,000"),
    ("Karachi", "Pakistan", "17,236,000"),
    ("Kinshasa", "DR Congo", "16,316,000"),
    ("Lagos", "Nigeria", "15,946,000"),
    ("Istanbul", "Türkiye", "15,847,000"),
    ("Buenos Aires", "Argentina", "15,490,000"),
];

#[component]
pub fn TableSticky() -> impl IntoView {
    install_stylesheet("example-table-sticky", include_str!("sticky.css"));

    view! {
        box(class = "table-sticky") {
            Table(columns = "48px 1fr 1fr 140px", sticky_header = true, label = "Largest cities") {
                TableHeader {
                    TableRow {
                        TableHead(index = 0_usize, align = CellAlign::End) {"#"}
                        TableHead(index = 1_usize) {"City"}
                        TableHead(index = 2_usize) {"Country"}
                        TableHead(index = 3_usize, align = CellAlign::End) {"Population"}
                    }
                }
                TableBody {
                    {CITIES
                        .into_iter()
                        .enumerate()
                        .map(|(row, (city, country, people))| view! {
                            TableRow(index = row) {
                                TableCell(index = 0_usize, align = CellAlign::End) {
                                    {(row + 1).to_string()}
                                }
                                TableCell(index = 1_usize, header = true) {{city}}
                                TableCell(index = 2_usize) {{country}}
                                TableCell(index = 3_usize, align = CellAlign::End) {{people}}
                            }
                        }.into_view())
                        .collect::<Vec<_>>()}
                }
            }
        }
    }
}
