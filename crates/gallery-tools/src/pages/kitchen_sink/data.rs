//! The data tiles: headline numbers, a chart, a table and a team list.

use gallery_kit::icons::{LucideProps, lucide};
use gallery_kit::prelude::IconSize;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Four headline numbers across the top.
#[component]
pub(crate) fn StatsRow() -> impl IntoView {
    view! {
        box(class = "sink__stats") {
            Stat(title = "Revenue", value = "$45,231", delta = "+20.1%", up = true, icon = lucide::CREDIT_CARD)
            Stat(title = "Subscribers", value = "2,350", delta = "+180", up = true, icon = lucide::USERS)
            Stat(title = "Churn", value = "1.9%", delta = "-0.4%", up = false, icon = lucide::TRENDING_DOWN)
            Stat(title = "Uptime", value = "99.98%", delta = "30 days", up = true, icon = lucide::ZAP)
        }
    }
}

/// One headline number.
#[component]
fn Stat(
    title: &'static str,
    value: &'static str,
    delta: &'static str,
    up: bool,
    icon: &'static str,
) -> impl IntoView {
    view! {
        Card(class = "sink__card sink__stat") {
            column(class = "sink__stat-body") {
                row(class = "sink__row sink__row--between") {
                    text(class = "sink__hint") {{title}}
                    box(class = "sink__stat-icon") { Lucide(icon = icon, size = IconSize::Sm) }
                }
                text(class = "sink__stat-value") {{value}}
                row(class = "sink__row") {
                    Badge(variant = if up { BadgeVariant::Success } else { BadgeVariant::Secondary }) {{delta}}
                    text(class = "sink__hint") {"from last month"}
                }
            }
        }
    }
}

/// A bar chart and an area chart over the same months.
#[component]
pub(crate) fn ChartTile() -> impl IntoView {
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
    let desktop = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0];
    let mobile = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];
    let series = |values: [f64; 6]| {
        months
            .iter()
            .zip(values)
            .map(|(month, value)| Datum::new(*month, value))
            .collect::<Vec<_>>()
    };
    let bars = vec![
        Series::new("Desktop", series(desktop)).toned(1),
        Series::new("Mobile", series(mobile)).toned(2),
    ];
    view! {
        Card(class = "sink__card") {
            CardHeader {
                CardTitle {"Visitors"}
                CardDescription {"January to June 2026"}
            }
            CardContent {
                column(class = "sink__center") {
                    Chart(series = bars, kind = ChartKind::Bar, width = 280.0, height = 180.0, label = "Visitors by month")
                }
            }
            CardFooter {
                column(class = "sink__stack-tight") {
                    row(class = "sink__row") {
                        text(class = "sink__label") {"Trending up by 5.2% this month"}
                        Lucide(icon = lucide::TRENDING_UP, size = IconSize::Sm)
                    }
                    text(class = "sink__hint") {"Showing total visitors for the last six months."}
                }
            }
        }
    }
}

/// A table of invoices with status badges.
#[component]
pub(crate) fn InvoicesTile() -> impl IntoView {
    view! {
        Card(class = "sink__card sink__card--flush") {
            CardHeader {
                CardTitle {"Invoices"}
                CardDescription {"Recent payments."}
            }
            CardContent {
                Table(columns = "1fr auto auto", label = "Invoices") {
                    TableHeader {
                        TableRow {
                            TableHead(index = 0_usize) {"No."}
                            TableHead(index = 1_usize) {"Status"}
                            TableHead(index = 2_usize, align = CellAlign::End) {"Amount"}
                        }
                    }
                    TableBody {
                        InvoiceRow(row = 0, id = "#3201", status = "Paid", amount = "$250.00")
                        InvoiceRow(row = 1, id = "#3202", status = "Pending", amount = "$150.00")
                        InvoiceRow(row = 2, id = "#3203", status = "Overdue", amount = "$350.00")
                        InvoiceRow(row = 3, id = "#3204", status = "Paid", amount = "$450.00")
                    }
                }
            }
        }
    }
}

/// One invoice row.
#[component]
fn InvoiceRow(
    row: usize,
    id: &'static str,
    status: &'static str,
    amount: &'static str,
) -> impl IntoView {
    let variant = match status {
        "Paid" => BadgeVariant::Success,
        "Pending" => BadgeVariant::Warning,
        _ => BadgeVariant::Destructive,
    };
    view! {
        TableRow(index = row) {
            TableCell(index = 0_usize, header = true) { text(class = "sink__mono") {{id}} }
            TableCell(index = 1_usize) { Badge(variant = variant) {{status}} }
            TableCell(index = 2_usize, align = CellAlign::End) {{amount}}
        }
    }
}

/// An avatar group and a list of members with their roles.
#[component]
pub(crate) fn TeamTile() -> impl IntoView {
    view! {
        Card(class = "sink__card") {
            CardHeader {
                CardTitle {"Team members"}
                CardDescription {"Invite your team to collaborate."}
            }
            CardContent {
                column(class = "sink__form") {
                    row(class = "sink__row sink__row--between") {
                        AvatarGroup(size = AvatarSize::Lg) {
                            Avatar(size = AvatarSize::Lg, label = "Sofia Davis", class = "sink__avatar sink__avatar--1") { AvatarFallback {"SD"} }
                            Avatar(size = AvatarSize::Lg, label = "Jackson Lee", class = "sink__avatar sink__avatar--2") { AvatarFallback {"JL"} }
                            Avatar(size = AvatarSize::Lg, label = "Isabella Nguyen", class = "sink__avatar sink__avatar--3") { AvatarFallback {"IN"} }
                            AvatarGroupCount {"+4"}
                        }
                        Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                            Lucide(icon = lucide::PLUS)
                            text {"Invite"}
                        }
                    }
                    Member(initials = "SD", name = "Sofia Davis", email = "m@example.com", role = "Owner", tone = 1)
                    Member(initials = "JL", name = "Jackson Lee", email = "p@example.com", role = "Member", tone = 2)
                    Member(initials = "IN", name = "Isabella Nguyen", email = "i@example.com", role = "Viewer", tone = 3)
                }
            }
        }
    }
}

/// One member row.
#[component]
fn Member(
    initials: &'static str,
    name: &'static str,
    email: &'static str,
    role: &'static str,
    tone: usize,
) -> impl IntoView {
    let class = format!("sink__avatar sink__avatar--{tone}");
    view! {
        row(class = "sink__member") {
            Avatar(label = name, class = class) { AvatarFallback {{initials}} }
            column(class = "sink__grow sink__member-text") {
                text(class = "sink__label") {{name}}
                text(class = "sink__hint") {{email}}
            }
            Badge(variant = BadgeVariant::Outline) {{role}}
        }
    }
}
