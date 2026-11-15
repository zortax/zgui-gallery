//! The rows of the `billing` schema, derived from the users so the two schemas agree.

use super::clock::{NOW, civil_from_days, days_from_civil};
use super::generate::Rows;
use super::rng::Rng;
use super::value::Value;

const DAY: i64 = 86_400;

/// One row of `billing.plans`: id, code, name, price in cents, interval, seats.
type Plan = (
    i64,
    &'static str,
    &'static str,
    i64,
    &'static str,
    Option<i64>,
);

const PLANS: [Plan; 4] = [
    (1, "free", "Free", 0, "month", Some(1)),
    (2, "starter", "Starter", 1_900, "month", Some(3)),
    (3, "team", "Team", 7_900, "month", Some(15)),
    (4, "enterprise", "Enterprise", 149_900, "year", None),
];

pub fn plans() -> Rows {
    PLANS
        .iter()
        .map(|(id, code, name, price, interval, seats)| {
            vec![
                Value::Int(*id),
                Value::text(code),
                Value::text(name),
                Value::Money(*price),
                Value::text(interval),
                seats.map_or(Value::Null, Value::Int),
            ]
        })
        .collect()
}

/// One subscription per user on a paid plan.
pub fn subscriptions(rng: &mut Rng, users: &Rows) -> Rows {
    let mut out = Vec::new();
    for user in users {
        let (Value::Int(user_id), Value::Int(plan), Value::Time(signed_up)) =
            (&user[0], &user[4], &user[5])
        else {
            continue;
        };
        if *plan == 1 {
            continue;
        }
        let started = (signed_up + rng.range(DAY, 21 * DAY)).min(NOW - 3600);
        let status = *rng.weighted(&[
            ("active", 82),
            ("canceled", 11),
            ("past_due", 4),
            ("trialing", 3),
        ]);
        let canceled = (status == "canceled")
            .then(|| started + rng.range(DAY, (NOW - started).max(2 * DAY)))
            .map_or(Value::Null, Value::Time);
        let monthly = match plan {
            2 => 1_900,
            3 => 7_900 * rng.range(1, 7),
            _ => 149_900 / 12,
        };
        let mrr = if status == "canceled" { 0 } else { monthly };
        out.push(vec![
            Value::Int(50_001 + out.len() as i64),
            Value::Int(*user_id),
            Value::Int(*plan),
            Value::text(status),
            Value::Time(started),
            canceled,
            Value::Money(mrr),
        ]);
    }
    out
}

/// The last three monthly invoices of every subscription, oldest first.
pub fn invoices(rng: &mut Rng, subscriptions: &Rows) -> Rows {
    let mut issued = Vec::new();
    for sub in subscriptions {
        let (Value::Int(id), Value::Time(started), Value::Money(mrr)) = (&sub[0], &sub[4], &sub[6])
        else {
            continue;
        };
        let amount = if *mrr == 0 { 1_900 } else { *mrr };
        let mut at = *started;
        while at < NOW {
            if NOW - at < 92 * DAY {
                issued.push((at, *id, amount));
            }
            at += 30 * DAY;
        }
    }
    issued.sort_unstable();
    issued.truncate(10_000);
    issued
        .into_iter()
        .enumerate()
        .map(|(index, (at, sub, amount))| {
            let recent = NOW - at < 12 * DAY;
            let status = if recent && rng.chance(0.55) {
                "open"
            } else {
                *rng.weighted(&[("paid", 94), ("uncollectible", 4), ("void", 2)])
            };
            let paid = (status == "paid")
                .then(|| (at + rng.range(60, 4 * DAY)).min(NOW))
                .map_or(Value::Null, Value::Time);
            let currency = *rng.weighted(&[("USD", 70), ("EUR", 22), ("GBP", 8)]);
            vec![
                Value::Int(700_001 + index as i64),
                Value::Int(sub),
                Value::text(&format!("INV-2026-{:06}", 4_211 + index)),
                Value::Money(amount),
                Value::text(currency),
                Value::text(status),
                Value::Time(at),
                paid,
            ]
        })
        .collect()
}

/// `mrr_by_month`: recurring revenue at the end of each of the last 24 months.
pub fn mrr_by_month(subscriptions: &Rows) -> Rows {
    let (year, month, _) = civil_from_days(NOW.div_euclid(DAY));
    (0..24)
        .rev()
        .map(|back| {
            let m = year * 12 + (month - 1) - back;
            let first = days_from_civil(m / 12, m % 12 + 1, 1) * DAY;
            let next = days_from_civil((m + 1) / 12, (m + 1) % 12 + 1, 1) * DAY;
            let (mut mrr, mut new, mut churned) = (0, 0, 0);
            for sub in subscriptions {
                let started = matches!(sub[4], Value::Time(t) if t < next);
                let gone = matches!(sub[5], Value::Time(t) if t < next);
                if matches!(sub[4], Value::Time(t) if t >= first && t < next) {
                    new += 1;
                }
                if matches!(sub[5], Value::Time(t) if t >= first && t < next) {
                    churned += 1;
                }
                if let (true, false, Value::Money(cents)) = (started, gone, &sub[6]) {
                    mrr += if *cents == 0 { 1_900 } else { *cents };
                }
            }
            vec![
                Value::Date(first / DAY),
                Value::Money(mrr),
                Value::Int(new),
                Value::Int(churned),
            ]
        })
        .collect()
}
