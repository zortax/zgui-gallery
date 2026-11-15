//! The rows of the `public` schema, generated from a seed.

use std::collections::HashSet;

use super::clock::{NOW, days_from_civil};
use super::people::{BROWSERS, COUNTRIES, DOMAINS, EVENTS, PATHS, REFERRERS, ascii};
use super::rng::Rng;
use super::value::Value;

pub type Rows = Vec<Vec<Value>>;

const DAY: i64 = 86_400;

/// Ten thousand sign-ups since January 2024, more of them recently, in id order.
pub fn users(rng: &mut Rng) -> Rows {
    let start = days_from_civil(2024, 1, 15) * DAY;
    let mut times: Vec<i64> = (0..10_000)
        .map(|_| start + ((NOW - start) as f64 * rng.unit().sqrt()) as i64)
        .collect();
    times.sort_unstable();
    let mut taken = HashSet::new();
    times
        .into_iter()
        .enumerate()
        .map(|(index, signed_up)| {
            let (country, pool) = *rng.weighted(COUNTRIES);
            let first = *rng.pick(pool.first_names());
            let last = *rng.pick(pool.last_names());
            let domain = *rng.weighted(DOMAINS);
            let mut local = format!("{}.{}", ascii(first), ascii(last));
            if !taken.insert(local.clone()) {
                local = format!("{local}{}", rng.range(2, 99));
                taken.insert(local.clone());
            }
            let plan = *rng.weighted(&[(1, 62), (2, 22), (3, 12), (4, 4)]);
            let last_seen = if rng.chance(0.09) {
                Value::Null
            } else {
                let span = (NOW - signed_up).max(60);
                let recent = rng.unit().powi(3);
                Value::Time(NOW - (span as f64 * recent) as i64)
            };
            let referrer = if rng.chance(0.46) {
                Value::Null
            } else {
                Value::text(rng.pick(REFERRERS))
            };
            vec![
                Value::Int(index as i64 + 1),
                Value::text(&format!("{local}@{domain}")),
                Value::text(&format!("{first} {last}")),
                Value::text(country),
                Value::Int(plan),
                Value::Time(signed_up),
                last_seen,
                Value::Bool(rng.chance(0.87)),
                referrer,
            ]
        })
        .collect()
}

/// The last three days of product analytics.
pub fn events(rng: &mut Rng) -> Rows {
    let mut times: Vec<i64> = (0..10_000).map(|_| NOW - rng.range(0, 3 * DAY)).collect();
    times.sort_unstable();
    times
        .into_iter()
        .enumerate()
        .map(|(index, at)| {
            let name = *rng.weighted(EVENTS);
            let page = matches!(name, "page_view" | "click");
            let timed = matches!(name, "page_view" | "query_run");
            let duration = if timed {
                Value::Int((40.0 * (rng.unit() * 5.4).exp()) as i64)
            } else {
                Value::Null
            };
            vec![
                Value::Int(8_812_001 + index as i64),
                Value::Int(rng.range(1, 10_001)),
                Value::text(name),
                if page {
                    Value::text(rng.pick(PATHS))
                } else {
                    Value::Null
                },
                duration,
                Value::Time(at),
            ]
        })
        .collect()
}

/// Two weeks of sessions; the ones that started in the last half hour are still open.
pub fn sessions(rng: &mut Rng) -> Rows {
    let mut times: Vec<i64> = (0..6_400).map(|_| NOW - rng.range(0, 14 * DAY)).collect();
    times.sort_unstable();
    times
        .into_iter()
        .map(|started| {
            let uuid = (u128::from(rng.next()) << 64 | u128::from(rng.next()))
                & !(0xF000_u128 << 64)
                | (0x4000_u128 << 64);
            let device = *rng.weighted(&[("desktop", 64), ("mobile", 30), ("tablet", 6)]);
            let open = NOW - started < 1800 || rng.chance(0.03);
            let ended = if open {
                Value::Null
            } else {
                Value::Time((started + rng.range(60, 5400)).min(NOW))
            };
            vec![
                Value::Uuid(uuid),
                Value::Int(rng.range(1, 10_001)),
                Value::text(device),
                Value::text(rng.pick(BROWSERS)),
                Value::Time(started),
                ended,
            ]
        })
        .collect()
}

/// `active_users`: everyone seen in the last thirty days.
pub fn active_users(users: &Rows) -> Rows {
    users
        .iter()
        .filter(|u| matches!(u[6], Value::Time(t) if t >= NOW - 30 * DAY))
        .map(|u| vec![u[0].clone(), u[1].clone(), u[3].clone(), u[6].clone()])
        .collect()
}

/// `daily_signups`: sign-ups per day over the last year.
pub fn daily_signups(users: &Rows) -> Rows {
    let today = NOW.div_euclid(DAY);
    let mut counts = vec![(0_i64, 0_i64); 365];
    for user in users {
        if let (Value::Time(t), Value::Bool(verified)) = (&user[5], &user[7]) {
            let back = today - t.div_euclid(DAY);
            if (0..365).contains(&back) {
                let slot = &mut counts[364 - back as usize];
                slot.0 += 1;
                slot.1 += i64::from(*verified);
            }
        }
    }
    counts
        .into_iter()
        .enumerate()
        .map(|(index, (signups, verified))| {
            vec![
                Value::Date(today - 364 + index as i64),
                Value::Int(signups),
                Value::Int(verified),
            ]
        })
        .collect()
}
