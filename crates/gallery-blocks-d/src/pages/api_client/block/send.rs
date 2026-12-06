use std::rc::Rc;
use std::sync::Arc;
use zgui::time::{Duration, Instant};

use zgui::prelude::*;

use super::compose::outgoing;
use super::server::respond;
use super::workspace::Workspace;

/// Sending requests: what goes out, the wait, and cancelling it.
impl Workspace {
    /// Sends the request of tab `tab` in the active environment.
    ///
    /// The server is a worker thread: `blocking` answers the request there, and the UI task
    /// awaiting it resumes on the UI thread. The rest of the exchange — the time the network
    /// takes, as the answer's own timing says — is a timeout on the window's clock. Either half
    /// can be cancelled: the task while the server works, the timeout while the bytes travel.
    /// The tab's last response stays in place, dimmed, until this one replaces it.
    pub fn send(self, tab: u32) {
        let sender = self.sender;
        if sender
            .flights
            .with_untracked(|f| f.iter().any(|f| f.tab == tab))
        {
            return;
        }
        let request = self.request(tab);
        let snap = request.snapshot();
        let env = self.env.active.get_untracked();
        let out = outgoing(&snap, env, self.now());
        let ticket = sender.ticket();
        sender.take_off(tab, ticket);

        let server = Arc::clone(&self.server.get_value());
        let timers = sender.timers.get_value();
        let task = spawn_local(async move {
            let sent = out.clone();
            let (answered, took) = blocking(move || {
                let started = Instant::now();
                (respond(&server, &sent), started.elapsed())
            })
            .await;
            if !sender.live(ticket) {
                return;
            }
            let total = match &answered {
                Ok(response) => Duration::from_secs_f32(response.timing.total() / 1000.0),
                Err(_) => Duration::from_millis(30),
            };
            let arrive = move || {
                if !sender.live(ticket) {
                    return;
                }
                sender.land(ticket);
                match answered {
                    Ok(response) => {
                        let response = Rc::new(response);
                        request.response.set(Some(Rc::clone(&response)));
                        let at = self.now();
                        self.history
                            .push(at, tab, env, &out.url, Rc::new(snap), response);
                    }
                    Err(why) => self.say_error("Could not send the request".into(), why),
                }
            };
            match timers {
                Some(timers) => {
                    let handle = timers.set_timeout(total.saturating_sub(took), arrive);
                    sender.arrivals.update_value(|a| a.push((ticket, handle)));
                }
                None => arrive(),
            }
        });
        sender.tasks.update_value(|t| t.push((ticket, task)));
    }

    /// Stops waiting for tab `tab`'s request. Whatever the server says is thrown away, and the
    /// last response comes back out from under the dimming.
    pub fn cancel(self, tab: u32) {
        let flight = self
            .sender
            .flights
            .with_untracked(|f| f.iter().find(|f| f.tab == tab).copied());
        if let Some(flight) = flight {
            self.sender.land(flight.ticket);
        }
    }
}
