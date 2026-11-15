use zgui::prelude::*;
use zgui::view::time::TimeoutHandle;

use super::bluetooth::Bluetooth;
use super::data::{INPUTS, OUTPUTS, PowerMode, START_CHARGE, START_OUTPUT, START_TIME};
use super::inbox::Inbox;
use super::media::Media;
use super::session::{Ending, Surface};
use super::wifi::Wifi;

/// What the flyout shows: its main page, or one of the pages a tile's arrow opens.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Main,
    Wifi,
    Bluetooth,
    Power,
    Sound,
}

/// The desktop's state. Every field is a signal handle, so `Shell` is `Copy`. Its methods, and
/// those of the parts it holds (`Wifi`, `Bluetooth`, `Media`, `Inbox`), are the only code that
/// changes it.
#[derive(Copy, Clone)]
pub struct Shell {
    /// Whether the quick settings flyout is open.
    pub open: RwSignal<bool, LocalStorage>,
    pub page: RwSignal<Page, LocalStorage>,
    /// The control that opened the current page, which gets the focus back on the way out.
    pub opener: StoredValue<Option<NodeRef>, LocalStorage>,
    pub locked: RwSignal<bool, LocalStorage>,
    /// The tray button, which gets the focus back when the flyout closes from the keyboard.
    pub tray: NodeRef,
    /// The power menu or the end-session dialog, when one is open.
    pub surface: RwSignal<Option<Surface>, LocalStorage>,
    /// Seconds left before the end-session dialog acts by itself.
    pub grace: RwSignal<u32, LocalStorage>,
    /// The session ending, while the screen is dark.
    pub ending: RwSignal<Option<Ending>, LocalStorage>,
    /// The dark screen's timer. Dropping the handle cancels it.
    pub(super) dark: StoredValue<Option<TimeoutHandle>, LocalStorage>,
    /// The time of day, in seconds since midnight.
    pub now: RwSignal<u32, LocalStorage>,
    /// Screen brightness and output volume, in percent.
    pub brightness: RwSignal<f64, LocalStorage>,
    pub volume: RwSignal<f64, LocalStorage>,
    pub muted: RwSignal<bool, LocalStorage>,
    /// The chosen sound output and input, by index into `OUTPUTS` and `INPUTS`.
    pub output: RwSignal<usize, LocalStorage>,
    pub input: RwSignal<usize, LocalStorage>,
    pub power: RwSignal<PowerMode, LocalStorage>,
    /// The battery's charge, in percent.
    pub charge: RwSignal<f64, LocalStorage>,
    pub night_light: RwSignal<bool, LocalStorage>,
    pub dnd: RwSignal<bool, LocalStorage>,
    pub airplane: RwSignal<bool, LocalStorage>,
    pub dark_style: RwSignal<bool, LocalStorage>,
    pub screen_share: RwSignal<bool, LocalStorage>,
    pub wifi: Wifi,
    pub bluetooth: Bluetooth,
    pub media: Media,
    pub inbox: Inbox,
    /// Whether Wi-Fi and Bluetooth were on when airplane mode went on, to bring them back.
    radios: StoredValue<(bool, bool), LocalStorage>,
}

impl Shell {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new_local(true),
            page: RwSignal::new_local(Page::Main),
            opener: StoredValue::new_local(None),
            locked: RwSignal::new_local(false),
            tray: NodeRef::new(),
            surface: RwSignal::new_local(None),
            grace: RwSignal::new_local(0),
            ending: RwSignal::new_local(None),
            dark: StoredValue::new_local(None),
            now: RwSignal::new_local(START_TIME),
            brightness: RwSignal::new_local(90.0),
            volume: RwSignal::new_local(45.0),
            muted: RwSignal::new_local(false),
            output: RwSignal::new_local(START_OUTPUT),
            input: RwSignal::new_local(0),
            power: RwSignal::new_local(PowerMode::Balanced),
            charge: RwSignal::new_local(START_CHARGE),
            night_light: RwSignal::new_local(false),
            dnd: RwSignal::new_local(false),
            airplane: RwSignal::new_local(false),
            dark_style: RwSignal::new_local(true),
            screen_share: RwSignal::new_local(false),
            wifi: Wifi::new(),
            bluetooth: Bluetooth::new(),
            media: Media::new(),
            inbox: Inbox::new(),
            radios: StoredValue::new_local((true, true)),
        }
    }

    /// One second passes: the clock moves, the track plays on and the battery drains at the
    /// rate the power mode sets.
    pub fn tick(self) {
        self.now.update(|now| *now = (*now + 1) % 86_400);
        self.media.tick();
        self.tick_grace();
        let drain = 1.0 / (self.power.get_untracked().minutes_per_percent() * 60.0);
        self.charge
            .update(|charge| *charge = (*charge - drain).max(1.0));
    }

    /// Opens or closes the flyout from its tray button.
    pub fn toggle_open(self) {
        if self.open.get_untracked() {
            self.close();
        } else {
            self.page.set(Page::Main);
            self.open.set(true);
        }
    }

    /// Closes the flyout. It opens on its main page next time.
    pub fn close(self) {
        self.open.set(false);
        self.wifi.cancel();
        self.page.set(Page::Main);
    }

    /// Slides a page in over the main one; `from` is the control that asked, which gets the
    /// focus back when the page closes.
    pub fn show(self, page: Page, from: NodeRef) {
        self.opener.set_value(Some(from));
        if page == Page::Bluetooth {
            self.bluetooth.scan();
        }
        self.page.set(page);
    }

    /// Where a page sits in the flyout's one cell: in view, slid off to the left (the main page
    /// under a sub-page), or waiting off to the right (every other sub-page).
    pub fn place(self, page: Page) -> &'static str {
        let current = self.page.get();
        if current == page {
            "center"
        } else if page == Page::Main {
            "left"
        } else {
            "right"
        }
    }

    /// Back to the main page, with the focus on the control the page was opened from.
    pub fn back(self) {
        if self.page.get_untracked() == Page::Main {
            return;
        }
        self.wifi.cancel();
        self.page.set(Page::Main);
        if let Some(opener) = self.opener.get_value() {
            opener.focus();
        }
    }

    /// Escape steps out: from a page to the main page, then out of the flyout, giving the
    /// focus back to the tray button.
    pub fn escape(self) {
        if self.page.get_untracked() == Page::Main {
            self.close();
            self.tray.focus();
        } else {
            self.back();
        }
    }

    pub fn lock(self) {
        self.close();
        self.surface.set(None);
        self.locked.set(true);
    }

    pub fn unlock(self) {
        self.locked.set(false);
    }

    pub fn set_volume(self, volume: f64) {
        self.volume.set(volume);
        if volume > 0.0 && self.muted.get_untracked() {
            self.muted.set(false);
        }
    }

    pub fn toggle_mute(self) {
        self.muted.update(|muted| *muted = !*muted);
    }

    /// The output in use. Headphones that disconnect hand the sound back to the speakers,
    /// and get it again when they return.
    pub fn output_in_use(self) -> usize {
        let chosen = self.output.get();
        if self.port_ready(OUTPUTS[chosen].device) {
            chosen
        } else {
            0
        }
    }

    /// The input in use, by the same rule.
    pub fn input_in_use(self) -> usize {
        let chosen = self.input.get();
        if self.port_ready(INPUTS[chosen].device) {
            chosen
        } else {
            0
        }
    }

    /// Whether a port is there: built-in ones always are, Bluetooth ones while connected.
    pub fn port_ready(self, device: Option<usize>) -> bool {
        device.is_none_or(|device| self.bluetooth.is_connected(device))
    }

    pub fn set_wifi(self, on: bool) {
        if on {
            self.airplane.set(false);
        }
        self.wifi.set_on(on);
    }

    pub fn set_bluetooth(self, on: bool) {
        if on {
            self.airplane.set(false);
        }
        self.bluetooth.set_on(on);
    }

    /// Airplane mode turns both radios off, and turning it off brings back the ones that were on.
    pub fn set_airplane(self, on: bool) {
        if on == self.airplane.get_untracked() {
            return;
        }
        if on {
            let radios = (
                self.wifi.on.get_untracked(),
                self.bluetooth.on.get_untracked(),
            );
            self.radios.set_value(radios);
            self.wifi.set_on(false);
            self.bluetooth.set_on(false);
            self.airplane.set(true);
        } else {
            self.airplane.set(false);
            let (wifi, bluetooth) = self.radios.get_value();
            self.wifi.set_on(wifi);
            self.bluetooth.set_on(bluetooth);
        }
    }

    /// Power Saver from the tile: on from any mode, and off back to Balanced.
    pub fn toggle_power_saver(self) {
        let next = if self.power.get_untracked() == PowerMode::PowerSaver {
            PowerMode::Balanced
        } else {
            PowerMode::PowerSaver
        };
        self.power.set(next);
    }

    /// Minutes of battery left at the current rate.
    pub fn minutes_left(self) -> u32 {
        (self.charge.get() * self.power.get().minutes_per_percent()).round() as u32
    }
}
