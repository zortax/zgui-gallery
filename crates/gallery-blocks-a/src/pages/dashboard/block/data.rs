#![allow(
    clippy::inconsistent_digit_grouping,
    reason = "prices are cents, grouped as 249_00"
)]
use gallery_kit::icons::lucide;
use zgui_ui::prelude::{Date, DateRange, Datum, Series};

/// The reporting periods the tabs switch between.
pub const PERIODS: &[(&str, &str)] = &[
    ("7d", "7 days"),
    ("30d", "30 days"),
    ("90d", "90 days"),
    ("12m", "12 months"),
];

/// The day the dashboard is looking back from.
pub const TODAY: Date = Date::clamped(2026, 10, 15);

/// The dates a period covers, ending today.
pub fn range_for(period: &str) -> DateRange {
    let start = match period {
        "7d" => TODAY.add_days(-6),
        "30d" => TODAY.add_days(-29),
        "90d" => TODAY.add_days(-89),
        _ => TODAY.add_months(-12).add_days(1),
    };
    DateRange::between(start, TODAY)
}

/// One headline number.
#[derive(Clone, Debug, PartialEq)]
pub struct Kpi {
    pub label: &'static str,
    pub value: &'static str,
    pub change: f64,
    /// Whether a fall is the good direction, as it is for churn.
    pub lower_is_better: bool,
    pub icon: &'static str,
}

pub fn kpis(period: &str) -> Vec<Kpi> {
    let (revenue, orders, customers, churn) = match period {
        "7d" => (
            ("$12,480", 8.2),
            ("1,284", 5.4),
            ("+214", 12.6),
            ("2.1%", -0.3),
        ),
        "30d" => (
            ("$45,231", 20.1),
            ("5,120", 11.8),
            ("+873", 18.3),
            ("2.4%", -0.4),
        ),
        "90d" => (
            ("$128,904", 14.7),
            ("14,982", 9.6),
            ("+2,431", 7.2),
            ("2.9%", 0.6),
        ),
        _ => (
            ("$512,330", 32.5),
            ("61,204", 24.1),
            ("+9,812", 28.9),
            ("3.1%", -1.2),
        ),
    };
    vec![
        Kpi {
            label: "Revenue",
            value: revenue.0,
            change: revenue.1,
            lower_is_better: false,
            icon: lucide::DOLLAR_SIGN,
        },
        Kpi {
            label: "Orders",
            value: orders.0,
            change: orders.1,
            lower_is_better: false,
            icon: lucide::SHOPPING_CART,
        },
        Kpi {
            label: "New customers",
            value: customers.0,
            change: customers.1,
            lower_is_better: false,
            icon: lucide::USERS,
        },
        Kpi {
            label: "Churn rate",
            value: churn.0,
            change: churn.1,
            lower_is_better: true,
            icon: lucide::USER_MINUS,
        },
    ]
}

/// Revenue for this period and the same period a year before, in thousands of dollars.
pub fn revenue(period: &str) -> Vec<Series> {
    let labels: Vec<String> = match period {
        "7d" => ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"]
            .map(str::to_owned)
            .to_vec(),
        "30d" => (0..10)
            .map(|step| short_date(TODAY.add_days(-27 + step * 3)))
            .collect(),
        "90d" => (0..13).map(|week| format!("W{}", 30 + week)).collect(),
        _ => [
            "Nov", "Dec", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
        ]
        .map(str::to_owned)
        .to_vec(),
    };
    let scale = match period {
        "7d" => 1.8,
        "30d" => 4.5,
        "90d" => 9.9,
        _ => 42.7,
    };
    let this_year = wave(labels.len(), scale, 0.0, 1.18);
    let last_year = wave(labels.len(), scale, 1.3, 0.92);
    vec![
        Series::new("This year", points(&labels, &this_year)).toned(1),
        Series::new("Last year", points(&labels, &last_year)).toned(2),
    ]
}

fn points(labels: &[String], values: &[f64]) -> Vec<Datum> {
    labels
        .iter()
        .zip(values)
        .map(|(label, value)| Datum::new(label.clone(), *value))
        .collect()
}

/// A plausible, repeatable curve: a gentle rise with a weekly ripple.
fn wave(count: usize, scale: f64, phase: f64, growth: f64) -> Vec<f64> {
    (0..count)
        .map(|index| {
            let step = index as f64;
            let trend = 1.0 + (growth - 1.0) * step / count.max(1) as f64;
            let ripple = 0.16 * (step * 1.7 + phase).sin() + 0.08 * (step * 0.6 + phase).cos();
            ((scale * trend * (1.0 + ripple)) * 10.0).round() / 10.0
        })
        .collect()
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub fn short_date(date: Date) -> String {
    format!("{} {}", MONTHS[usize::from(date.month()) - 1], date.day())
}

/// Something a teammate did.
pub struct Activity {
    pub initials: &'static str,
    pub name: &'static str,
    pub action: &'static str,
    pub detail: &'static str,
    pub when: &'static str,
}

pub const ACTIVITY: &[Activity] = &[
    Activity {
        initials: "OM",
        name: "Olivia Martin",
        action: "closed a deal with",
        detail: "Northwind Traders",
        when: "12m",
    },
    Activity {
        initials: "JL",
        name: "Jackson Lee",
        action: "refunded order",
        detail: "ORD-7838",
        when: "48m",
    },
    Activity {
        initials: "IN",
        name: "Isabella Nguyen",
        action: "published",
        detail: "Autumn campaign",
        when: "2h",
    },
    Activity {
        initials: "WK",
        name: "William Kim",
        action: "invited",
        detail: "3 new teammates",
        when: "5h",
    },
    Activity {
        initials: "SD",
        name: "Sofia Davis",
        action: "updated pricing for",
        detail: "Pro plan",
        when: "1d",
    },
];

/// One row of the orders table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub id: &'static str,
    pub customer: &'static str,
    pub email: &'static str,
    pub status: &'static str,
    pub date: Date,
    pub cents: i64,
}

pub fn orders() -> Vec<Order> {
    let order = |id, customer, email, status, days_ago: i32, cents| Order {
        id,
        customer,
        email,
        status,
        date: TODAY.add_days(-days_ago),
        cents,
    };
    vec![
        order(
            "ORD-7845",
            "Liam Johnson",
            "liam@example.com",
            "Paid",
            0,
            250_00,
        ),
        order(
            "ORD-7844",
            "Olivia Smith",
            "olivia@example.com",
            "Pending",
            0,
            150_00,
        ),
        order(
            "ORD-7843",
            "Noah Williams",
            "noah@example.com",
            "Paid",
            1,
            350_00,
        ),
        order(
            "ORD-7842",
            "Emma Brown",
            "emma@example.com",
            "Paid",
            1,
            450_00,
        ),
        order(
            "ORD-7841",
            "Ava Garcia",
            "ava@example.com",
            "Failed",
            2,
            89_00,
        ),
        order(
            "ORD-7840",
            "Lucas Miller",
            "lucas@example.com",
            "Paid",
            2,
            1_249_00,
        ),
        order(
            "ORD-7839",
            "Mia Davis",
            "mia@example.com",
            "Pending",
            3,
            74_50,
        ),
        order(
            "ORD-7838",
            "Ethan Wilson",
            "ethan@example.com",
            "Refunded",
            4,
            199_00,
        ),
        order(
            "ORD-7837",
            "Amelia Moore",
            "amelia@example.com",
            "Paid",
            5,
            612_00,
        ),
        order(
            "ORD-7836",
            "James Taylor",
            "james@example.com",
            "Paid",
            6,
            38_00,
        ),
        order(
            "ORD-7835",
            "Harper Thomas",
            "harper@example.com",
            "Paid",
            7,
            925_00,
        ),
        order(
            "ORD-7834",
            "Benjamin Lee",
            "ben@example.com",
            "Pending",
            8,
            410_00,
        ),
    ]
}

/// `123456` becomes `$1,234.56`.
pub fn money(cents: i64) -> String {
    let dollars = (cents / 100).to_string();
    let mut grouped = String::new();
    for (index, digit) in dollars.chars().enumerate() {
        if index > 0 && (dollars.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("${grouped}.{:02}", cents % 100)
}
