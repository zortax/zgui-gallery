use core::time::Duration;

use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::view::time::{IntervalHandle, TimeoutHandle};

use super::data::DEVICES;

/// How long connecting, pairing and finding the next device take.
const CONNECT: Duration = Duration::from_millis(1_400);
const PAIR: Duration = Duration::from_millis(2_200);
const FIND: Duration = Duration::from_millis(1_100);

/// The height of a section heading and of a device row, in CSS pixels, as `block.css` sets
/// them. Rows are placed at multiples of these, which is what lets them slide.
pub const HEADING: f32 = 32.0;
pub const ROW: f32 = 52.0;
/// The space above the second heading.
const GAP: f32 = 8.0;

/// Where one device stands.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Link {
    Connected,
    Disconnected,
    Connecting,
    /// Found by a scan, not paired.
    Found,
    Pairing,
    /// Not found yet.
    Unseen,
}

/// The tray's Bluetooth icons, in the order of their slot.
pub const TRAY_ICONS: &[&str] = &[
    lucide::BLUETOOTH,
    lucide::BLUETOOTH_CONNECTED,
    lucide::BLUETOOTH_OFF,
];

/// Bluetooth: on or off, the paired devices, and a scan for others.
#[derive(Copy, Clone)]
pub struct Bluetooth {
    pub on: RwSignal<bool, LocalStorage>,
    pub links: RwSignal<Vec<Link>, LocalStorage>,
    /// Paired devices in the order they were paired, which is the order they are listed in.
    pub paired: RwSignal<Vec<usize>, LocalStorage>,
    /// Unpaired devices in the order the scan found them.
    pub found: RwSignal<Vec<usize>, LocalStorage>,
    pub scanning: RwSignal<bool, LocalStorage>,
    scan: StoredValue<Option<IntervalHandle>, LocalStorage>,
    /// One pending connection or pairing per device. Dropping a handle abandons it.
    timers: StoredValue<Vec<Option<TimeoutHandle>>, LocalStorage>,
    /// The devices that were connected when Bluetooth went off, to reconnect.
    resume: StoredValue<Vec<usize>, LocalStorage>,
}

impl Bluetooth {
    pub fn new() -> Self {
        let links = DEVICES
            .iter()
            .map(|device| match (device.paired, device.connected) {
                (true, true) => Link::Connected,
                (true, false) => Link::Disconnected,
                _ => Link::Unseen,
            })
            .collect();
        Self {
            on: RwSignal::new_local(true),
            links: RwSignal::new_local(links),
            paired: RwSignal::new_local(
                (0..DEVICES.len()).filter(|i| DEVICES[*i].paired).collect(),
            ),
            found: RwSignal::new_local(Vec::new()),
            scanning: RwSignal::new_local(false),
            scan: StoredValue::new_local(None),
            timers: StoredValue::new_local(DEVICES.iter().map(|_| None).collect()),
            resume: StoredValue::new_local(Vec::new()),
        }
    }

    pub fn link(self, index: usize) -> Link {
        self.links.with(|links| links[index])
    }

    pub fn is_connected(self, index: usize) -> bool {
        self.link(index) == Link::Connected
    }

    fn set_link(self, index: usize, link: Link) {
        self.links.update(|links| links[index] = link);
    }

    fn after(self, index: usize, wait: Duration, then: impl FnOnce() + 'static) {
        let handle = set_timeout(wait, then);
        self.timers
            .update_value(|timers| timers[index] = Some(handle));
    }

    /// A device's row was pressed: connect, disconnect or pair it.
    pub fn choose(self, index: usize) {
        if !self.on.get_untracked() {
            return;
        }
        match self.links.with_untracked(|links| links[index]) {
            Link::Connected => self.set_link(index, Link::Disconnected),
            Link::Disconnected => {
                self.set_link(index, Link::Connecting);
                self.after(index, CONNECT, move || {
                    self.set_link(index, Link::Connected)
                });
            }
            Link::Found => {
                self.set_link(index, Link::Pairing);
                self.after(index, PAIR, move || {
                    self.found.update(|found| found.retain(|i| *i != index));
                    self.paired.update(|paired| paired.push(index));
                    self.set_link(index, Link::Connected);
                });
            }
            Link::Connecting | Link::Pairing | Link::Unseen => {}
        }
    }

    /// Looks for devices nearby, finding one at a time until no unseen one is left.
    pub fn scan(self) {
        if !self.on.get_untracked() || self.scanning.get_untracked() {
            return;
        }
        self.scanning.set(true);
        self.scan.set_value(Some(set_interval(FIND, move || {
            let next = self
                .links
                .with_untracked(|links| links.iter().position(|link| *link == Link::Unseen));
            match next {
                Some(index) => {
                    self.set_link(index, Link::Found);
                    self.found.update(|found| found.push(index));
                }
                None => self.stop_scan(),
            }
        })));
    }

    fn stop_scan(self) {
        self.scanning.set(false);
        self.scan.set_value(None);
    }

    /// Turning Bluetooth off drops every connection; turning it on reconnects them.
    pub fn set_on(self, on: bool) {
        if on == self.on.get_untracked() {
            return;
        }
        self.on.set(on);
        if on {
            for index in self.resume.get_value() {
                self.set_link(index, Link::Connecting);
                self.after(index, CONNECT, move || {
                    self.set_link(index, Link::Connected)
                });
            }
            return;
        }
        self.stop_scan();
        self.timers
            .update_value(|timers| timers.iter_mut().for_each(|t| *t = None));
        let connected: Vec<usize> = self.links.with_untracked(|links| {
            (0..links.len())
                .filter(|i| links[*i] == Link::Connected)
                .collect()
        });
        self.resume.set_value(connected);
        self.links.update(|links| {
            for link in links.iter_mut() {
                *link = match *link {
                    Link::Connected | Link::Connecting => Link::Disconnected,
                    Link::Pairing => Link::Found,
                    other => other,
                };
            }
        });
    }

    /// Where a device's row sits: paired ones under the first heading, found ones under the
    /// second, and one not found yet in the slot it will appear in.
    pub fn row_top(self, index: usize) -> f32 {
        let paired = self.paired.get();
        if let Some(at) = paired.iter().position(|i| *i == index) {
            return HEADING + at as f32 * ROW;
        }
        let found = self.found.get();
        let at = found
            .iter()
            .position(|i| *i == index)
            .unwrap_or(found.len());
        self.others_top() + HEADING + at as f32 * ROW
    }

    /// Where the second heading sits, under the paired devices.
    pub fn others_top(self) -> f32 {
        HEADING + self.paired.with(Vec::len) as f32 * ROW + GAP
    }

    /// How tall the list is, with every found device in it.
    pub fn height(self) -> f32 {
        self.others_top() + HEADING + self.found.with(Vec::len) as f32 * ROW
    }

    /// What the tile says under its name.
    pub fn summary(self) -> String {
        if !self.on.get() {
            return "Off".to_owned();
        }
        let connected: Vec<usize> = self.links.with(|links| {
            (0..links.len())
                .filter(|i| links[*i] == Link::Connected)
                .collect()
        });
        match connected.as_slice() {
            [] => "On".to_owned(),
            [one] => DEVICES[*one].name.to_owned(),
            many => format!("{} devices", many.len()),
        }
    }

    /// Which of [`TRAY_ICONS`] the tray shows.
    pub fn tray_icon(self) -> usize {
        if !self.on.get() {
            2
        } else if self.links.with(|links| links.contains(&Link::Connected)) {
            1
        } else {
            0
        }
    }
}
