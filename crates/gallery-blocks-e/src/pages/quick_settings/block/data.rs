use gallery_kit::icons::lucide;

/// Who is signed in, and on which machine.
pub const USER: &str = "Mara Lindqvist";
pub const INITIALS: &str = "ML";
pub const HOST: &str = "mara@fjord";
/// The day shown in the panel and on the lock screen.
pub const DAY: &str = "Sat 17 Oct";
pub const LONG_DAY: &str = "Saturday, 17 October";
/// The time of day when the desktop appears, in seconds since midnight.
pub const START_TIME: u32 = 14 * 3_600 + 32 * 60 + 5;
/// The battery's charge when the desktop appears, in percent.
pub const START_CHARGE: f64 = 84.0;
pub const BATTERY_HEALTH: u32 = 92;
/// Where Night Light switches itself off again.
pub const NIGHT_LIGHT_UNTIL: &str = "Until 07:00";

/// How hard the machine runs, which is also how fast it drains the battery.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PowerMode {
    Performance,
    Balanced,
    PowerSaver,
}

impl PowerMode {
    pub const ALL: [Self; 3] = [Self::Performance, Self::Balanced, Self::PowerSaver];

    pub fn name(self) -> &'static str {
        match self {
            Self::Performance => "Performance",
            Self::Balanced => "Balanced",
            Self::PowerSaver => "Power Saver",
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            Self::Performance => "High performance and power usage",
            Self::Balanced => "Standard performance and power usage",
            Self::PowerSaver => "Reduced performance and power usage",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Performance => lucide::GAUGE,
            Self::Balanced => lucide::SCALE,
            Self::PowerSaver => lucide::LEAF,
        }
    }

    /// Minutes of use one percent of charge buys in this mode.
    pub fn minutes_per_percent(self) -> f64 {
        match self {
            Self::Performance => 1.8,
            Self::Balanced => 2.6,
            Self::PowerSaver => 3.5,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Performance => "performance",
            Self::Balanced => "balanced",
            Self::PowerSaver => "power-saver",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|mode| mode.key() == key)
            .unwrap_or(Self::Balanced)
    }
}

/// A wireless network in range.
#[derive(Copy, Clone, Debug)]
pub struct Network {
    pub name: &'static str,
    /// Bars, from 1 (weak) to 3 (strong).
    pub strength: u8,
    pub secured: bool,
    /// Whether its password is already saved.
    pub known: bool,
    pub band: &'static str,
}

const fn net(
    name: &'static str,
    strength: u8,
    secured: bool,
    known: bool,
    band: &'static str,
) -> Network {
    Network {
        name,
        strength,
        secured,
        known,
        band,
    }
}

pub const NETWORKS: &[Network] = &[
    net("Halden-5G", 3, true, true, "5 GHz"),
    net("Halden-2.4G", 3, true, true, "2.4 GHz"),
    net("Café Lindqvist", 2, false, false, "2.4 GHz"),
    net("TeliaGateway-8C21", 2, true, false, "5 GHz"),
    net("Fjordnet Guest", 2, true, false, "5 GHz"),
    net("DIRECT-7F-HP OfficeJet 8022", 1, true, false, "2.4 GHz"),
    net("eduroam", 1, true, false, "5 GHz"),
    net("Bergström", 1, true, false, "2.4 GHz"),
    net("NETGEAR-Apt12", 1, true, false, "2.4 GHz"),
    net("Vodafone-7A3F", 1, true, false, "5 GHz"),
    net("Lindholmen IoT", 1, true, false, "2.4 GHz"),
    net("AndroidAP_4410", 1, true, false, "5 GHz"),
    net("SL Wi-Fi", 1, false, false, "2.4 GHz"),
];

/// The network the machine is on when the desktop appears.
pub const HOME_NETWORK: usize = 0;
/// The shortest password a WPA network accepts.
pub const MIN_PASSWORD: usize = 8;

/// What a Bluetooth device is, which picks its icon.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DeviceKind {
    Headphones,
    Keyboard,
    Mouse,
    Phone,
    Speaker,
    Earbuds,
    Gamepad,
    Watch,
}

impl DeviceKind {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Headphones => lucide::HEADPHONES,
            Self::Keyboard => lucide::KEYBOARD,
            Self::Mouse => lucide::MOUSE,
            Self::Phone => lucide::SMARTPHONE,
            Self::Speaker => lucide::SPEAKER,
            Self::Earbuds => lucide::HEADSET,
            Self::Gamepad => lucide::GAMEPAD_2,
            Self::Watch => lucide::WATCH,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Headphones => "Headphones",
            Self::Keyboard => "Keyboard",
            Self::Mouse => "Mouse",
            Self::Phone => "Phone",
            Self::Speaker => "Speaker",
            Self::Earbuds => "Earbuds",
            Self::Gamepad => "Game controller",
            Self::Watch => "Watch",
        }
    }
}

/// A Bluetooth device: one already paired, or one a scan will find.
#[derive(Copy, Clone, Debug)]
pub struct Device {
    pub name: &'static str,
    pub kind: DeviceKind,
    pub paired: bool,
    pub connected: bool,
    /// Its own battery, in percent, for devices that report one.
    pub battery: Option<u8>,
}

const fn dev(
    name: &'static str,
    kind: DeviceKind,
    paired: bool,
    connected: bool,
    battery: Option<u8>,
) -> Device {
    Device {
        name,
        kind,
        paired,
        connected,
        battery,
    }
}

pub const DEVICES: &[Device] = &[
    dev("WH-1000XM5", DeviceKind::Headphones, true, true, Some(72)),
    dev("MX Keys Mini", DeviceKind::Keyboard, true, true, Some(45)),
    dev("MX Master 3S", DeviceKind::Mouse, true, false, Some(88)),
    dev("Pixel 8", DeviceKind::Phone, true, false, None),
    dev("JBL Flip 6", DeviceKind::Speaker, false, false, Some(60)),
    dev(
        "Galaxy Buds2 Pro",
        DeviceKind::Earbuds,
        false,
        false,
        Some(35),
    ),
    dev(
        "Xbox Wireless Controller",
        DeviceKind::Gamepad,
        false,
        false,
        None,
    ),
    dev("Mara’s Watch", DeviceKind::Watch, false, false, Some(81)),
];

/// The headphones, which are also a sound output and input while they are connected.
pub const HEADPHONES: usize = 0;

/// Where sound can go, or come from.
#[derive(Copy, Clone, Debug)]
pub struct Port {
    pub name: &'static str,
    pub detail: &'static str,
    pub icon: &'static str,
    /// The Bluetooth device it belongs to, when it is only there while that is connected.
    pub device: Option<usize>,
}

pub const OUTPUTS: &[Port] = &[
    Port {
        name: "Speakers",
        detail: "Built-in Audio",
        icon: lucide::SPEAKER,
        device: None,
    },
    Port {
        name: "WH-1000XM5",
        detail: "Bluetooth",
        icon: lucide::HEADPHONES,
        device: Some(HEADPHONES),
    },
    Port {
        name: "Dell U2723QE",
        detail: "DisplayPort 1",
        icon: lucide::MONITOR_SPEAKER,
        device: None,
    },
];

/// The headphones are the output when the desktop appears.
pub const START_OUTPUT: usize = 1;

pub const INPUTS: &[Port] = &[
    Port {
        name: "Internal Microphone",
        detail: "Built-in Audio",
        icon: lucide::MIC,
        device: None,
    },
    Port {
        name: "WH-1000XM5 Headset",
        detail: "Bluetooth",
        icon: lucide::HEADSET,
        device: Some(HEADPHONES),
    },
];

/// A track in the media player's queue.
#[derive(Copy, Clone, Debug)]
pub struct Track {
    pub title: &'static str,
    pub artist: &'static str,
    /// In seconds.
    pub length: u32,
    /// Its cover: two colours for a gradient.
    pub cover: (&'static str, &'static str),
}

pub const TRACKS: &[Track] = &[
    Track {
        title: "Northern Lines",
        artist: "Ilse Marén",
        length: 245,
        cover: ("#3b5bdb", "#e64980"),
    },
    Track {
        title: "Salt and Cedar",
        artist: "The Low Hours",
        length: 212,
        cover: ("#2b8a3e", "#fab005"),
    },
    Track {
        title: "Glass Harbour",
        artist: "Ilse Marén",
        length: 278,
        cover: ("#5f3dc4", "#15aabf"),
    },
];

/// Where the player is when the desktop appears: track and second.
pub const START_TRACK: usize = 0;
pub const START_POSITION: u32 = 102;
pub const PLAYER_APP: &str = "Amberol";

/// The application a notification came from.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum App {
    Chat,
    Calendar,
    Mail,
    Software,
    Files,
}

impl App {
    pub const ALL: [Self; 5] = [
        Self::Chat,
        Self::Calendar,
        Self::Mail,
        Self::Software,
        Self::Files,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Chat => "Chat",
            Self::Calendar => "Calendar",
            Self::Mail => "Mail",
            Self::Software => "Software",
            Self::Files => "Files",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Chat => lucide::MESSAGE_CIRCLE,
            Self::Calendar => lucide::CALENDAR,
            Self::Mail => lucide::MAIL,
            Self::Software => lucide::PACKAGE,
            Self::Files => lucide::FOLDER_DOWN,
        }
    }

    /// The app's own colour, used for its badge.
    pub fn tint(self) -> &'static str {
        match self {
            Self::Chat => "#2f9e44",
            Self::Calendar => "#e8590c",
            Self::Mail => "#1c7ed6",
            Self::Software => "#ae3ec9",
            Self::Files => "#5c7cfa",
        }
    }
}

/// One notification. They are listed grouped by app, in the order of [`App::ALL`].
#[derive(Copy, Clone, Debug)]
pub struct Note {
    pub app: App,
    pub title: &'static str,
    pub body: &'static str,
    pub time: &'static str,
}

const fn note(app: App, title: &'static str, body: &'static str, time: &'static str) -> Note {
    Note {
        app,
        title,
        body,
        time,
    }
}

pub const NOTES: &[Note] = &[
    note(
        App::Chat,
        "Jonas Berg",
        "Pushed the fix to staging, can you take a look before 4?",
        "2 min",
    ),
    note(
        App::Chat,
        "Aino Virtanen",
        "Lunch on Monday? The new ramen place on Storgatan.",
        "18 min",
    ),
    note(
        App::Calendar,
        "Design review",
        "Starts in 15 minutes · Room Fjord, 3rd floor",
        "14:30",
    ),
    note(
        App::Mail,
        "Hetzner Online",
        "Your invoice R0021947312 for October is ready",
        "1 h",
    ),
    note(
        App::Mail,
        "Linnea Ek",
        "Re: Q4 roadmap draft. I added comments to section 3",
        "2 h",
    ),
    note(
        App::Software,
        "3 updates available",
        "Firefox 131.0.3, Mesa 24.2.4 and Linux 6.11.4",
        "3 h",
    ),
    note(
        App::Files,
        "Download complete",
        "kicad-8.0.5-x86_64.AppImage · 412 MB",
        "4 h",
    ),
];
