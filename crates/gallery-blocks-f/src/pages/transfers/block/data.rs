//! The transfers the client opens with, and the swarm they share.

use gallery_kit::icons::lucide;

/// What a transfer is, which decides its icon and its category.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Kind {
    Iso,
    Dataset,
    Game,
    Podcast,
    Software,
    Video,
}

impl Kind {
    pub fn icon(self) -> &'static str {
        match self {
            Kind::Iso => lucide::DISC_3,
            Kind::Dataset => lucide::DATABASE,
            Kind::Game => lucide::GAMEPAD_2,
            Kind::Podcast => lucide::PODCAST,
            Kind::Software => lucide::PACKAGE,
            Kind::Video => lucide::FILM,
        }
    }

    /// The name the stylesheet tints its icon by.
    pub fn slug(self) -> &'static str {
        match self {
            Kind::Iso => "iso",
            Kind::Dataset => "dataset",
            Kind::Game => "game",
            Kind::Podcast => "podcast",
            Kind::Software => "software",
            Kind::Video => "video",
        }
    }
}

/// The categories of the sidebar, each with the kind of transfer it holds.
pub const CATEGORIES: [(Kind, &str); 6] = [
    (Kind::Iso, "Linux ISOs"),
    (Kind::Dataset, "Datasets"),
    (Kind::Game, "Games"),
    (Kind::Podcast, "Podcasts"),
    (Kind::Software, "Software"),
    (Kind::Video, "Open movies"),
];

/// The trackers of the sidebar. Transfers over HTTP have none; a torrent with no tracker finds
/// its peers through the DHT alone.
pub const TRACKERS: [&str; 6] = [
    "torrent.ubuntu.com",
    "bttracker.debian.org",
    "torrent.fedoraproject.org",
    "academictorrents.com",
    "tracker.opentrackr.org",
    "Trackerless",
];

/// How a transfer travels.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Via {
    /// A torrent, from the tracker at this index of [`TRACKERS`].
    Torrent(usize),
    /// A plain download from this host.
    Http(&'static str),
}

/// What a transfer is doing.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum State {
    Downloading,
    Seeding,
    Paused,
    Queued,
    Checking,
    Error,
    Completed,
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            State::Downloading => "Downloading",
            State::Seeding => "Seeding",
            State::Paused => "Paused",
            State::Queued => "Queued",
            State::Checking => "Checking",
            State::Error => "Error",
            State::Completed => "Completed",
        }
    }

    /// The name the stylesheet colours it by.
    pub fn slug(self) -> &'static str {
        match self {
            State::Downloading => "downloading",
            State::Seeding => "seeding",
            State::Paused => "paused",
            State::Queued => "queued",
            State::Checking => "checking",
            State::Error => "error",
            State::Completed => "completed",
        }
    }

    /// Whether the transfer is going, or waiting its turn to: what Pause applies to.
    pub fn running(self) -> bool {
        matches!(
            self,
            State::Downloading | State::Seeding | State::Queued | State::Checking
        )
    }
}

/// One file of a transfer. A path with slashes sits in folders.
#[derive(Copy, Clone, Debug)]
pub struct FileSeed {
    pub path: &'static str,
    pub bytes: u64,
}

const fn file(path: &'static str, bytes: u64) -> FileSeed {
    FileSeed { path, bytes }
}

/// A transfer as the client opens with it.
#[derive(Copy, Clone, Debug)]
pub struct Seed {
    pub name: &'static str,
    pub kind: Kind,
    pub via: Via,
    pub piece: u64,
    pub files: &'static [FileSeed],
    /// The info hash of a torrent, or the URL of a download.
    pub source: &'static str,
    pub created: &'static str,
    pub comment: &'static str,
    pub save_path: &'static str,
    pub added: &'static str,
    pub state: State,
    /// How much is already there, from 0 to 1.
    pub progress: f64,
    /// A typical download and upload rate, in KiB/s.
    pub speed: f64,
    pub upload: f64,
    /// How many peers it is connected to, and what it has uploaded so far, as a ratio.
    pub peers: usize,
    pub ratio: f64,
    pub high: bool,
    pub error: Option<&'static str>,
}

const MIB: u64 = 1 << 20;
const KIB: u64 = 1 << 10;

#[rustfmt::skip]
pub const SEEDS: [Seed; 14] = [
    Seed {
        name: "ubuntu-24.04.1-desktop-amd64.iso", kind: Kind::Iso, via: Via::Torrent(0),
        source: "c8295ce630f2064f08440db1534e4992cfe4862a",
        piece: 4 * MIB, files: &[file("ubuntu-24.04.1-desktop-amd64.iso", 6_203_355_136)],
        created: "29 Aug 2024 · mktorrent 1.1",
        comment: "Ubuntu CD releases.ubuntu.com",
        save_path: "~/Downloads/ISOs", added: "16 Oct 2026, 21:14",
        state: State::Downloading, progress: 0.634, ratio: 0.08, high: false, error: None,
        speed: 9_400.0, upload: 380.0, peers: 18,
    },
    Seed {
        name: "debian-12.7.0-amd64-DVD-1.iso", kind: Kind::Iso, via: Via::Torrent(1),
        source: "1f5bd3b3cd2ac4e9e0c2b57e26a5af2bd44f0a71",
        piece: 4 * MIB, files: &[file("debian-12.7.0-amd64-DVD-1.iso", 3_994_091_520)],
        created: "31 Aug 2024 · mktorrent 1.1",
        comment: "\"Debian CD from cdimage.debian.org\"",
        save_path: "~/Downloads/ISOs", added: "2 Sep 2026, 08:40",
        state: State::Seeding, progress: 1.0, ratio: 2.41, high: false, error: None,
        speed: 0.0, upload: 640.0, peers: 11,
    },
    Seed {
        name: "Fedora-Workstation-Live-x86_64-41", kind: Kind::Iso, via: Via::Torrent(2),
        source: "7f4e3b1a96d2c0858e4f2b6d1c9a0e3f5b7d2c41",
        piece: 2 * MIB, files: &[
            file("Fedora-Workstation-Live-x86_64-41/Fedora-Workstation-Live-x86_64-41-1.4.iso", 2_357_198_848),
            file("Fedora-Workstation-Live-x86_64-41/Fedora-Workstation-41-1.4-x86_64-CHECKSUM", 1_234),
        ],
        created: "24 Oct 2024 · Fedora Release Engineering",
        comment: "Fedora 41 Workstation Live",
        save_path: "~/Downloads/ISOs", added: "17 Oct 2026, 09:02",
        state: State::Downloading, progress: 0.182, ratio: 0.02, high: false, error: None,
        speed: 4_300.0, upload: 210.0, peers: 14,
    },
    Seed {
        name: "archlinux-2024.10.01-x86_64.iso", kind: Kind::Iso, via: Via::Torrent(5),
        source: "a6e1d4b0f3c2e8579d1a4b6c8e0f2a3d5c7b9e10",
        piece: MIB, files: &[file("archlinux-2024.10.01-x86_64.iso", 1_203_765_248)],
        created: "1 Oct 2024 · mktorrent 1.1",
        comment: "Arch Linux 2024.10.01 (www.archlinux.org)",
        save_path: "~/Downloads/ISOs", added: "3 Oct 2026, 19:55",
        state: State::Completed, progress: 1.0, ratio: 1.00, high: false, error: None,
        speed: 0.0, upload: 0.0, peers: 0,
    },
    Seed {
        name: "linuxmint-22-cinnamon-64bit.iso", kind: Kind::Iso, via: Via::Torrent(4),
        source: "3be4c2f1a0d9e8b7c6a5f4e3d2c1b0a9f8e7d6c5",
        piece: 2 * MIB, files: &[file("linuxmint-22-cinnamon-64bit.iso", 2_970_021_888)],
        created: "23 Jul 2024 · Transmission/4.0.5",
        comment: "Linux Mint 22 \"Wilma\" Cinnamon",
        save_path: "~/Downloads/ISOs", added: "17 Oct 2026, 09:31",
        state: State::Queued, progress: 0.0, ratio: 0.0, high: false, error: None,
        speed: 5_800.0, upload: 260.0, peers: 16,
    },
    Seed {
        name: "coco2017-val", kind: Kind::Dataset, via: Via::Torrent(3),
        source: "f993c01f3c268b5d57219a38f8ec73ee7524421a",
        piece: MIB, files: &[
            file("coco2017-val/val2017.zip", 815_585_330),
            file("coco2017-val/annotations/annotations_trainval2017.zip", 252_907_541),
            file("coco2017-val/annotations/image_info_test2017.zip", 1_147_064),
            file("coco2017-val/README.md", 4_812),
        ],
        created: "12 Mar 2021 · Academic Torrents",
        comment: "COCO 2017 validation images and annotations (CC BY 4.0)",
        save_path: "~/datasets", added: "15 Oct 2026, 14:27",
        state: State::Downloading, progress: 0.713, ratio: 0.31, high: false, error: None,
        speed: 2_900.0, upload: 520.0, peers: 9,
    },
    Seed {
        name: "enwiki-20241001", kind: Kind::Dataset, via: Via::Torrent(3),
        source: "9b0e4d77c6f1a2e3b8d5c4f7e6a1b2c3d4e5f607",
        piece: 16 * MIB, files: &[
            file("enwiki-20241001/enwiki-20241001-pages-articles-multistream.xml.bz2", 22_883_428_111),
            file("enwiki-20241001/enwiki-20241001-pages-articles-multistream-index.txt.bz2", 255_312_113),
            file("enwiki-20241001/md5sums.txt", 214),
        ],
        created: "4 Oct 2024 · Academic Torrents",
        comment: "English Wikipedia articles dump (CC BY-SA 4.0)",
        save_path: "~/datasets", added: "11 Oct 2026, 23:12",
        state: State::Paused, progress: 0.370, ratio: 0.04, high: false, error: None,
        speed: 7_200.0, upload: 300.0, peers: 12,
    },
    Seed {
        name: "planet-241007.osm.pbf", kind: Kind::Dataset, via: Via::Torrent(4),
        source: "51d2a3c4e5f60718293a4b5c6d7e8f9012345678",
        piece: 64 * MIB, files: &[file("planet-241007.osm.pbf", 81_573_543_018)],
        created: "9 Oct 2024 · planet.openstreetmap.org",
        comment: "OpenStreetMap data © OpenStreetMap contributors, ODbL 1.0",
        save_path: "~/datasets/osm", added: "9 Oct 2026, 07:45",
        state: State::Checking, progress: 0.874, ratio: 0.12, high: false, error: None,
        speed: 11_500.0, upload: 900.0, peers: 15,
    },
    Seed {
        name: "0ad-0.27.0-unix", kind: Kind::Game, via: Via::Torrent(4),
        source: "e07f6a1b2c3d4e5f60718293a4b5c6d7e8f90a1b",
        piece: 2 * MIB, files: &[
            file("0ad-0.27.0-unix/0ad-0.27.0-unix-data.tar.xz", 1_632_034_816),
            file("0ad-0.27.0-unix/0ad-0.27.0-unix-build.tar.xz", 42_467_328),
            file("0ad-0.27.0-unix/0ad-0.27.0-unix-data.tar.xz.sha1sum", 89),
        ],
        created: "14 Oct 2026 · Wildfire Games",
        comment: "0 A.D. Alpha 27 \"Agni\" — game data update",
        save_path: "~/Games/0ad", added: "17 Oct 2026, 08:58",
        state: State::Downloading, progress: 0.447, ratio: 0.05, high: true, error: None,
        speed: 6_600.0, upload: 340.0, peers: 20,
    },
    Seed {
        name: "Kernel Panic — Episode 212.mp3",
        kind: Kind::Podcast, via: Via::Http("media.kernelpanic.fm"),
        source: "https://media.kernelpanic.fm/episodes/kp-212.mp3",
        piece: 64 * KIB, files: &[file("Kernel Panic — Episode 212.mp3", 61_034_496)],
        created: "Served with Last-Modified 16 Oct 2026",
        comment: "Episode 212: Scheduling, and why your laptop fan spins",
        save_path: "~/Podcasts/Kernel Panic", added: "17 Oct 2026, 09:35",
        state: State::Downloading, progress: 0.224, ratio: 0.0, high: false, error: None,
        speed: 1_650.0, upload: 0.0, peers: 0,
    },
    Seed {
        name: "The Byte-Sized Show 048.opus",
        kind: Kind::Podcast, via: Via::Http("cdn.bytesized.fm"),
        source: "https://cdn.bytesized.fm/shows/048.opus",
        piece: 32 * KIB, files: &[file("The Byte-Sized Show 048.opus", 41_943_040)],
        created: "Served with Last-Modified 14 Oct 2026",
        comment: "048: Floating point, again",
        save_path: "~/Podcasts/Byte-Sized", added: "17 Oct 2026, 07:10",
        state: State::Completed, progress: 1.0, ratio: 0.0, high: false, error: None,
        speed: 0.0, upload: 0.0, peers: 0,
    },
    Seed {
        name: "blender-4.2.3-linux-x64.tar.xz",
        kind: Kind::Software, via: Via::Http("download.blender.org"),
        source: "https://download.blender.org/release/Blender4.2/blender-4.2.3-linux-x64.tar.xz",
        piece: 256 * KIB, files: &[file("blender-4.2.3-linux-x64.tar.xz", 357_826_560)],
        created: "Served with Last-Modified 15 Oct 2026",
        comment: "Eight connections to one mirror",
        save_path: "~/Downloads", added: "17 Oct 2026, 09:20",
        state: State::Downloading, progress: 0.552, ratio: 0.0, high: false, error: None,
        speed: 5_400.0, upload: 0.0, peers: 0,
    },
    Seed {
        name: "Godot_v4.3-stable_linux.x86_64.zip",
        kind: Kind::Software, via: Via::Http("downloads.tuxfamily.org"),
        source: "https://downloads.tuxfamily.org/godotengine/4.3/Godot_v4.3-stable_linux.x86_64.zip",
        piece: 64 * KIB, files: &[file("Godot_v4.3-stable_linux.x86_64.zip", 59_768_832)],
        created: "Served with Last-Modified 15 Aug 2024",
        comment: "Mirror answered 503 Service Unavailable",
        save_path: "~/Downloads", added: "17 Oct 2026, 09:12",
        state: State::Error, progress: 0.121, ratio: 0.0, high: false,
        error: Some("HTTP 503 Service Unavailable from downloads.tuxfamily.org"),
        speed: 3_100.0, upload: 0.0, peers: 0,
    },
    Seed {
        name: "Sintel", kind: Kind::Video, via: Via::Torrent(4),
        source: "08ada5a7a6183aae1e09d831df6748d566095a10",
        piece: 128 * KIB, files: &[
            file("Sintel/Sintel.mp4", 129_241_752),
            file("Sintel/poster.jpg", 46_115),
            file("Sintel/Subtitles/Sintel.en.srt", 1_652),
            file("Sintel/Subtitles/Sintel.de.srt", 1_514),
            file("Sintel/Subtitles/Sintel.fr.srt", 1_652),
            file("Sintel/Subtitles/Sintel.nl.srt", 1_445),
        ],
        created: "28 Sep 2010 · Blender Foundation",
        comment: "Sintel, an open movie by the Blender Institute (CC BY 3.0)",
        save_path: "~/Videos", added: "28 Sep 2026, 18:03",
        state: State::Seeding, progress: 1.0, ratio: 4.87, high: false, error: None,
        speed: 0.0, upload: 410.0, peers: 7,
    },
];

/// The queue the client opens with, by index into [`SEEDS`]: what has not finished, in the
/// order it may start.
pub const QUEUE: [usize; 10] = [0, 2, 8, 5, 11, 9, 4, 6, 7, 12];

/// How many downloads may run at once. Force-started ones do not count.
pub const MAX_ACTIVE: usize = 6;

/// Free space on the download disk when the client opens, in bytes.
pub const FREE_SPACE: f64 = 195_884_000_000.0;

/// How many seconds of history the speed graph keeps.
pub const HISTORY: usize = 60;

/// Countries a peer can be in, by the code its flag is drawn from.
pub const COUNTRIES: [&str; 14] = [
    "de", "fr", "it", "nl", "at", "be", "ie", "pl", "ua", "jp", "ee", "lt", "hu", "ro",
];

/// Clients a peer can run.
pub const CLIENTS: [&str; 12] = [
    "qBittorrent 4.6.7",
    "qBittorrent 5.0.1",
    "Transmission 4.0.6",
    "Deluge 2.1.1",
    "libtorrent 2.0.10",
    "BiglyBT 3.7.0.0",
    "μTorrent 3.6.0",
    "rTorrent 0.10.0",
    "Tixati 3.29",
    "aria2 1.37.0",
    "WebTorrent 2.5.1",
    "Fragments 3.0.1",
];

/// How a peer is connected.
pub const LINKS: [&str; 4] = ["μTP", "TCP", "μTP, encrypted", "TCP, encrypted"];
