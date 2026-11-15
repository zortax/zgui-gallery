use core::time::Duration;

use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::view::time::TimeoutHandle;

use super::data::{HOME_NETWORK, MIN_PASSWORD, NETWORKS};

/// How long joining a network takes.
const JOIN: Duration = Duration::from_millis(1_800);

/// Where one network stands, as its row shows it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Link {
    Idle,
    /// Its row is open, asking for the password.
    Asking,
    Connecting,
    Connected,
}

/// The tray's network icons, in the order of their slot.
pub const TRAY_ICONS: &[&str] = &[
    lucide::WIFI,
    lucide::WIFI_HIGH,
    lucide::WIFI_LOW,
    lucide::WIFI_ZERO,
    lucide::WIFI_OFF,
    lucide::PLANE,
];

/// Wi-Fi: on or off, the network it is on, and joining another.
#[derive(Copy, Clone)]
pub struct Wifi {
    pub on: RwSignal<bool, LocalStorage>,
    pub connected: RwSignal<Option<usize>, LocalStorage>,
    pub connecting: RwSignal<Option<usize>, LocalStorage>,
    /// The network whose row is open for its password.
    pub asking: RwSignal<Option<usize>, LocalStorage>,
    pub password: RwSignal<String, LocalStorage>,
    /// What was wrong with the password, in the line kept for it under the field.
    pub error: RwSignal<Option<&'static str>, LocalStorage>,
    /// Networks whose password is saved.
    pub known: RwSignal<Vec<usize>, LocalStorage>,
    /// The network to rejoin when Wi-Fi comes back on.
    last: StoredValue<Option<usize>, LocalStorage>,
    /// The join in progress. Dropping the handle abandons it.
    timer: StoredValue<Option<TimeoutHandle>, LocalStorage>,
}

impl Wifi {
    pub fn new() -> Self {
        let known = (0..NETWORKS.len()).filter(|i| NETWORKS[*i].known).collect();
        Self {
            on: RwSignal::new_local(true),
            connected: RwSignal::new_local(Some(HOME_NETWORK)),
            connecting: RwSignal::new_local(None),
            asking: RwSignal::new_local(None),
            password: RwSignal::new_local(String::new()),
            error: RwSignal::new_local(None),
            known: RwSignal::new_local(known),
            last: StoredValue::new_local(Some(HOME_NETWORK)),
            timer: StoredValue::new_local(None),
        }
    }

    pub fn link(self, index: usize) -> Link {
        if self.connected.get() == Some(index) {
            Link::Connected
        } else if self.connecting.get() == Some(index) {
            Link::Connecting
        } else if self.asking.get() == Some(index) {
            Link::Asking
        } else {
            Link::Idle
        }
    }

    /// A network's row was pressed. An open or saved network is joined at once; any other
    /// opens its row for the password, and pressing it again closes it.
    pub fn choose(self, index: usize) {
        match self.link(index) {
            Link::Connected | Link::Connecting => {}
            Link::Asking => self.cancel(),
            Link::Idle => {
                let saved = self.known.with_untracked(|known| known.contains(&index));
                if NETWORKS[index].secured && !saved {
                    self.password.set(String::new());
                    self.error.set(None);
                    self.asking.set(Some(index));
                } else {
                    self.join(index);
                }
            }
        }
    }

    pub fn type_password(self, text: String) {
        self.password.set(text);
        if self.error.with_untracked(Option::is_some) {
            self.error.set(None);
        }
    }

    /// Joins the network asking for its password, if the password can be a WPA one.
    pub fn submit(self) {
        let Some(index) = self.asking.get_untracked() else {
            return;
        };
        let length = self.password.with_untracked(|p| p.chars().count());
        if length == 0 {
            self.error.set(Some("Enter the network’s password."));
        } else if length < MIN_PASSWORD {
            self.error
                .set(Some("Wi-Fi passwords are at least 8 characters."));
        } else {
            self.join(index);
        }
    }

    /// Closes a row that is asking for a password.
    pub fn cancel(self) {
        if self.asking.get_untracked().is_some() {
            self.asking.set(None);
            self.error.set(None);
        }
    }

    /// Leaves the current network and joins `index`, which takes a moment.
    fn join(self, index: usize) {
        self.asking.set(None);
        self.error.set(None);
        self.connected.set(None);
        self.connecting.set(Some(index));
        self.timer.set_value(Some(set_timeout(JOIN, move || {
            self.connecting.set(None);
            self.connected.set(Some(index));
            self.last.set_value(Some(index));
            self.known.update(|known| {
                if !known.contains(&index) {
                    known.push(index);
                }
            });
        })));
    }

    /// Turning Wi-Fi off drops the network; turning it on rejoins the last one.
    pub fn set_on(self, on: bool) {
        if on == self.on.get_untracked() {
            return;
        }
        self.on.set(on);
        if on {
            if let Some(index) = self.last.get_value() {
                self.join(index);
            }
        } else {
            self.timer.set_value(None);
            self.cancel();
            self.connecting.set(None);
            self.connected.set(None);
        }
    }

    /// What the tile says under its name.
    pub fn summary(self) -> String {
        if !self.on.get() {
            "Off".to_owned()
        } else if let Some(index) = self.connected.get() {
            NETWORKS[index].name.to_owned()
        } else if self.connecting.get().is_some() {
            "Connecting…".to_owned()
        } else {
            "Not connected".to_owned()
        }
    }

    /// Which of [`TRAY_ICONS`] the tray shows.
    pub fn tray_icon(self, airplane: bool) -> usize {
        if airplane {
            return 5;
        }
        if !self.on.get() {
            return 4;
        }
        match self.connected.get() {
            Some(index) => 3 - usize::from(NETWORKS[index].strength.min(3)),
            None => 3,
        }
    }
}
