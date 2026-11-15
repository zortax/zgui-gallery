use std::sync::OnceLock;

use super::billing;
use super::generate::{self, Rows};
use super::rng::Rng;

/// Every relation's rows, in the order of `catalog::RELATIONS`.
///
/// Plain, immutable data behind a `OnceLock`: the server side of the simulation. It is built by
/// whichever thread asks first, which is normally a query worker rather than the UI thread.
pub struct Database {
    pub relations: Vec<Rows>,
}

static DATABASE: OnceLock<Database> = OnceLock::new();

pub fn database() -> &'static Database {
    DATABASE.get_or_init(|| {
        let mut rng = Rng::new(0x5EED_A11C);
        let users = generate::users(&mut rng);
        let events = generate::events(&mut rng);
        let sessions = generate::sessions(&mut rng);
        let active = generate::active_users(&users);
        let daily = generate::daily_signups(&users);
        let subscriptions = billing::subscriptions(&mut rng, &users);
        let invoices = billing::invoices(&mut rng, &subscriptions);
        let mrr = billing::mrr_by_month(&subscriptions);
        Database {
            relations: vec![
                users,
                events,
                sessions,
                active,
                daily,
                billing::plans(),
                subscriptions,
                invoices,
                mrr,
            ],
        }
    })
}
