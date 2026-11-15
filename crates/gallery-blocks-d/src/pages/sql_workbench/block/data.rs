//! The consoles open when the workbench starts, and what ran before it did.

use super::runner::Outcome;

/// Saved query files: a title, the text, and whether it has unsaved changes.
pub static QUERY_FILES: &[(&str, &str, bool)] = &[
    ("signups.sql", SIGNUPS_SQL, false),
    ("revenue.sql", REVENUE_SQL, false),
    ("scratch.sql", SCRATCH_SQL, true),
];

pub const SIGNUPS_SQL: &str = "\
-- Sign-ups from Germany, newest first
SELECT id, email, referrer, plan_id, signed_up_at,
       last_seen_at, is_verified, full_name
FROM users
WHERE country = 'DE'
ORDER BY signed_up_at DESC
LIMIT 5000;

-- Where our users come from
SELECT country, count(*) AS users
FROM users
GROUP BY country
ORDER BY users DESC;

-- Slow page views in the last three days
SELECT * FROM events
WHERE name = 'page_view' AND duration_ms > 2000
ORDER BY duration_ms DESC;
";

pub const REVENUE_SQL: &str = "\
-- MRR by plan, live subscriptions only
SELECT p.name AS plan,
       count(*) AS subscribers,
       sum(s.mrr) AS mrr,
       round(avg(s.mrr), 2) AS arpu,
       count(*) FILTER (WHERE s.status = 'past_due') AS past_due
FROM billing.subscriptions s
JOIN billing.plans p ON p.id = s.plan_id
WHERE s.status <> 'canceled'
GROUP BY p.name
ORDER BY mrr DESC;

SELECT month, mrr, new_subscriptions, churned
FROM billing.mrr_by_month
ORDER BY month DESC
LIMIT 12;
";

pub const SCRATCH_SQL: &str = "\
-- Open invoices, largest first
SELECT number, amount, currency, status, issued_at, paid_at
FROM billing.invoices
WHERE status = 'open'
ORDER BY amount DESC;

SELECT id, emial, country
FROM users
WHERE last_seen_at IS NULL;

SELECT version();
";

/// Earlier today: minutes before now, the statement, and what came of it.
#[rustfmt::skip]
pub static EARLIER: &[(i64, &str, Outcome)] = &[
    (31, "SELECT count(*) FROM events", Outcome::Rows(1, 214)),
    (24, "SELECT * FROM billing.plans", Outcome::Rows(4, 231)),
    (17, "UPDATE users SET referrer = NULL WHERE referrer = ''", Outcome::Failed),
    (9, "SELECT * FROM billing.invoices WHERE status = 'uncollectible'", Outcome::Cancelled),
];
