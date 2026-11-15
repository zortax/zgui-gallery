use zgui::prelude::*;
use zgui::view::time::{IntervalHandle, TimeoutHandle, Timers};

/// A request on its way: which tab sent it, its ticket, and when it left on the sender's clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Flight {
    pub tab: u32,
    pub ticket: u64,
    pub left_ms: u64,
}

/// What is in flight. Each tab can have one request out at a time; each has a ticket, so a
/// cancelled request's late answer is recognised and dropped.
#[derive(Clone, Copy)]
pub struct Sender {
    pub flights: RwSignal<Vec<Flight>, LocalStorage>,
    /// The worker tasks, and the rest of each round trip once the server has answered.
    pub(super) tasks: StoredValue<Vec<(u64, Task)>, LocalStorage>,
    pub(super) arrivals: StoredValue<Vec<(u64, TimeoutHandle)>, LocalStorage>,
    pub(super) tickets: StoredValue<u64, LocalStorage>,
    /// Ticks every 100 ms while anything is in flight, for the elapsed time.
    pub clock_ms: RwSignal<u64, LocalStorage>,
    pub(super) ticker: StoredValue<Option<IntervalHandle>, LocalStorage>,
    /// The window's timers, taken where the client is built: a listener in a menu or a popover
    /// has timers that die with it.
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
}

impl Sender {
    pub fn new() -> Self {
        Self {
            flights: RwSignal::new_local(Vec::new()),
            tasks: StoredValue::new_local(Vec::new()),
            arrivals: StoredValue::new_local(Vec::new()),
            tickets: StoredValue::new_local(0),
            clock_ms: RwSignal::new_local(0),
            ticker: StoredValue::new_local(None),
            timers: StoredValue::new_local(Timers::current()),
        }
    }

    /// The flight of tab `tab`. Tracked.
    pub fn flight(self, tab: u32) -> Option<Flight> {
        self.flights
            .with(|f| f.iter().find(|f| f.tab == tab).copied())
    }

    pub fn is_sending(self, tab: u32) -> bool {
        self.flight(tab).is_some()
    }

    /// How long tab `tab`'s request has been out, in milliseconds. Tracked.
    pub fn elapsed(self, tab: u32) -> u64 {
        self.flight(tab)
            .map_or(0, |f| self.clock_ms.get().saturating_sub(f.left_ms))
    }

    pub(super) fn ticket(self) -> u64 {
        let ticket = self.tickets.get_value() + 1;
        self.tickets.set_value(ticket);
        ticket
    }

    /// Whether `ticket` is still a request someone is waiting for.
    pub(super) fn live(self, ticket: u64) -> bool {
        self.flights
            .with_untracked(|f| f.iter().any(|f| f.ticket == ticket))
    }

    /// Starts the clock if this is the first request out.
    pub(super) fn take_off(self, tab: u32, ticket: u64) {
        let left_ms = self.clock_ms.get_untracked();
        self.flights.update(|f| {
            f.push(Flight {
                tab,
                ticket,
                left_ms,
            })
        });
        if self.ticker.with_value(Option::is_none) {
            let clock = self.clock_ms;
            let ticker = self.timers.get_value().map(|t| {
                t.set_interval(std::time::Duration::from_millis(100), move || {
                    clock.update(|ms| *ms += 100);
                })
            });
            self.ticker.set_value(ticker);
        }
    }

    /// The request with `ticket` is over, one way or the other. Dropping its task and its
    /// timeout cancels whichever half was still running.
    pub(super) fn land(self, ticket: u64) {
        self.flights.update(|f| f.retain(|f| f.ticket != ticket));
        self.tasks.update_value(|t| {
            if let Some(at) = t.iter().position(|(n, _)| *n == ticket) {
                t.remove(at).1.cancel();
            }
        });
        self.arrivals
            .update_value(|a| a.retain(|(n, _)| *n != ticket));
        if self.flights.with_untracked(Vec::is_empty) {
            self.ticker.set_value(None);
        }
    }
}
