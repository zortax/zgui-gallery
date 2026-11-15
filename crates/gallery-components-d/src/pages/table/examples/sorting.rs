use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Name,
    Plan,
    Revenue,
}

#[derive(Clone, Copy)]
struct Customer {
    name: &'static str,
    plan: &'static str,
    revenue: u32,
}

const CUSTOMERS: [(&str, &str, u32); 6] = [
    ("Acme Corp", "Enterprise", 48_200),
    ("Globex", "Pro", 12_900),
    ("Initech", "Starter", 1_200),
    ("Umbrella", "Enterprise", 73_400),
    ("Hooli", "Pro", 9_850),
    ("Stark Industries", "Enterprise", 120_000),
];

type Sort = RwSignal<(Key, ColumnSort), LocalStorage>;

#[component]
pub fn TableSorting() -> impl IntoView {
    install_stylesheet("example-table-sorting", include_str!("sorting.css"));
    let sort: Sort = RwSignal::new_local((Key::Revenue, ColumnSort::Descending));
    let rows = move || {
        let (key, direction) = sort.get();
        let mut rows = CUSTOMERS
            .map(|(name, plan, revenue)| Customer {
                name,
                plan,
                revenue,
            })
            .to_vec();
        rows.sort_by(|a, b| match key {
            Key::Name => a.name.cmp(b.name),
            Key::Plan => a.plan.cmp(b.plan),
            Key::Revenue => a.revenue.cmp(&b.revenue),
        });
        if direction == ColumnSort::Descending {
            rows.reverse();
        }
        rows
    };
    // A row's position follows the sort, for the row index a reader is told.
    let position = move |name: &str| rows().iter().position(|row| row.name == name).unwrap_or(0);

    view! {
        column(class = "table-sorting") {
            Table(columns = "1fr 1fr 140px", label = "Customers") {
                TableHeader {
                    TableRow {
                        SortableHead(column = 0, key = Key::Name, title = "Customer", sort = sort)
                        SortableHead(column = 1, key = Key::Plan, title = "Plan", sort = sort)
                        SortableHead(column = 2, key = Key::Revenue, title = "Revenue", sort = sort)
                    }
                }
                TableBody {
                    // Keyed by name, so a re-sort moves rows instead of rebuilding them.
                    for customer in move || rows(), key = |customer: &Customer| customer.name {
                        TableRow(index = Signal::derive_local(move || position(customer.name))) {
                            TableCell(index = 0_usize, header = true) {{customer.name}}
                            TableCell(index = 1_usize) {{customer.plan}}
                            TableCell(index = 2_usize, align = CellAlign::End) {
                                {money(customer.revenue)}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A header whose label sorts the column; `sort` tells the header (and a reader) the direction.
#[component]
fn SortableHead(column: usize, key: Key, title: &'static str, sort: Sort) -> impl IntoView {
    let state = Signal::derive_local(move || {
        let (by, direction) = sort.get();
        if by == key {
            direction
        } else {
            ColumnSort::None
        }
    });
    let icon = Signal::derive_local(move || match state.get() {
        ColumnSort::Ascending => lucide::ARROW_UP,
        ColumnSort::Descending => lucide::ARROW_DOWN,
        ColumnSort::None => lucide::ARROW_UP_DOWN,
    });
    let align = if column == 2 {
        CellAlign::End
    } else {
        CellAlign::Start
    };

    view! {
        TableHead(index = column, align = align, sort = state, class = "table-sorting__head") {
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "table-sorting__sort",
                on:click = move |_| sort.set((key, state.get_untracked().next()))
            ) {
                {title}
                Lucide(icon = icon, class = "table-sorting__icon")
            }
        }
    }
}

/// `48200` as `$48,200`.
fn money(amount: u32) -> String {
    let digits = amount.to_string();
    let mut out = String::from("$");
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
