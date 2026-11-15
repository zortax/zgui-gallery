use gallery_kit::icons::lucide;
use zgui::prelude::*;

use super::data::{NIGHT_LIGHT_UNTIL, PowerMode};
use super::shell::{Page, Shell};

/// One of the quick settings tiles.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Wifi,
    Bluetooth,
    PowerMode,
    NightLight,
    DoNotDisturb,
    Airplane,
    DarkStyle,
    ScreenShare,
}

impl Tile {
    pub const ALL: [Self; 8] = [
        Self::Wifi,
        Self::Bluetooth,
        Self::PowerMode,
        Self::NightLight,
        Self::DoNotDisturb,
        Self::Airplane,
        Self::DarkStyle,
        Self::ScreenShare,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Wifi => "Wi-Fi",
            Self::Bluetooth => "Bluetooth",
            Self::PowerMode => "Power Mode",
            Self::NightLight => "Night Light",
            Self::DoNotDisturb => "Do Not Disturb",
            Self::Airplane => "Airplane Mode",
            Self::DarkStyle => "Dark Style",
            Self::ScreenShare => "Screen Share",
        }
    }

    /// The icons the tile switches between, on first.
    pub fn icons(self) -> &'static [&'static str] {
        match self {
            Self::Wifi => &[lucide::WIFI, lucide::WIFI_OFF],
            Self::Bluetooth => &[lucide::BLUETOOTH, lucide::BLUETOOTH_OFF],
            Self::PowerMode => &[lucide::GAUGE, lucide::SCALE, lucide::LEAF],
            Self::NightLight => &[lucide::SUN_MOON],
            Self::DoNotDisturb => &[lucide::BELL_OFF, lucide::BELL],
            Self::Airplane => &[lucide::PLANE],
            Self::DarkStyle => &[lucide::MOON_STAR],
            Self::ScreenShare => &[lucide::SCREEN_SHARE, lucide::SCREEN_SHARE_OFF],
        }
    }

    /// The page its arrow opens, for the tiles that have one.
    pub fn page(self) -> Option<Page> {
        match self {
            Self::Wifi => Some(Page::Wifi),
            Self::Bluetooth => Some(Page::Bluetooth),
            Self::PowerMode => Some(Page::Power),
            _ => None,
        }
    }

    /// A class-safe name.
    pub fn key(self) -> &'static str {
        match self {
            Self::Wifi => "wifi",
            Self::Bluetooth => "bluetooth",
            Self::PowerMode => "power",
            Self::NightLight => "night-light",
            Self::DoNotDisturb => "dnd",
            Self::Airplane => "airplane",
            Self::DarkStyle => "dark-style",
            Self::ScreenShare => "screen-share",
        }
    }
}

/// The tiles, read and toggled.
impl Shell {
    pub fn tile_on(self, tile: Tile) -> bool {
        match tile {
            Tile::Wifi => self.wifi.on.get(),
            Tile::Bluetooth => self.bluetooth.on.get(),
            Tile::PowerMode => self.power.get() == PowerMode::PowerSaver,
            Tile::NightLight => self.night_light.get(),
            Tile::DoNotDisturb => self.dnd.get(),
            Tile::Airplane => self.airplane.get(),
            Tile::DarkStyle => self.dark_style.get(),
            Tile::ScreenShare => self.screen_share.get(),
        }
    }

    /// The tile's own toggle was pressed.
    pub fn toggle_tile(self, tile: Tile) {
        match tile {
            Tile::Wifi => self.set_wifi(!self.wifi.on.get_untracked()),
            Tile::Bluetooth => self.set_bluetooth(!self.bluetooth.on.get_untracked()),
            Tile::PowerMode => self.toggle_power_saver(),
            Tile::NightLight => self.night_light.update(|on| *on = !*on),
            Tile::DoNotDisturb => self.dnd.update(|on| *on = !*on),
            Tile::Airplane => self.set_airplane(!self.airplane.get_untracked()),
            Tile::DarkStyle => self.dark_style.update(|on| *on = !*on),
            Tile::ScreenShare => self.screen_share.update(|on| *on = !*on),
        }
    }

    /// The line under the tile's name.
    pub fn tile_summary(self, tile: Tile) -> String {
        let on_off = |on: bool| if on { "On" } else { "Off" }.to_owned();
        match tile {
            Tile::Wifi => self.wifi.summary(),
            Tile::Bluetooth => self.bluetooth.summary(),
            Tile::PowerMode => self.power.get().name().to_owned(),
            Tile::NightLight if self.night_light.get() => NIGHT_LIGHT_UNTIL.to_owned(),
            Tile::NightLight => "Off".to_owned(),
            Tile::DoNotDisturb => on_off(self.dnd.get()),
            Tile::Airplane => on_off(self.airplane.get()),
            Tile::DarkStyle => on_off(self.dark_style.get()),
            Tile::ScreenShare if self.screen_share.get() => "Entire screen".to_owned(),
            Tile::ScreenShare => "Not sharing".to_owned(),
        }
    }

    /// Which of the tile's [`Tile::icons`] shows.
    pub fn tile_icon(self, tile: Tile) -> usize {
        let on = self.tile_on(tile);
        match tile {
            Tile::PowerMode => match self.power.get() {
                PowerMode::Performance => 0,
                PowerMode::Balanced => 1,
                PowerMode::PowerSaver => 2,
            },
            Tile::Wifi | Tile::Bluetooth | Tile::DoNotDisturb | Tile::ScreenShare => {
                usize::from(!on)
            }
            _ => 0,
        }
    }
}
