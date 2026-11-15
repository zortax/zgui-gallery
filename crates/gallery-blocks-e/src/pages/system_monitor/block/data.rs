use gallery_kit::icons::lucide;

/// The machine being watched.
pub const HOST: &str = "kestrel";
pub const SYSTEM: &str = "Arch Linux · 6.11.4-arch1-1";
pub const CPU_MODEL: &str = "Intel Core i7-1165G7 · 4 cores, 8 threads · 2.80 GHz";
pub const CORES: usize = 8;
/// In GiB.
pub const MEMORY_TOTAL: f64 = 15.4;
pub const SWAP_TOTAL: f64 = 8.0;
/// What the kernel, caches and everything not listed here hold, in GiB.
pub const MEMORY_OTHER: f64 = 1.85;
/// How long the machine has been up when the monitor opens, in seconds.
pub const UPTIME: u64 = 3 * 86_400 + 4 * 3_600 + 12 * 60 + 55;
/// How many samples a history keeps: one a second, a minute and one more, so the graph has
/// a point waiting just past its right edge while it scrolls.
pub const HISTORY: usize = 61;

/// One process as it was when the monitor opened. The live values drift from these.
#[derive(Copy, Clone, Debug)]
pub struct Process {
    pub pid: u32,
    pub parent: Option<u32>,
    pub name: &'static str,
    pub user: &'static str,
    pub command: &'static str,
    pub icon: &'static str,
    /// The usual share of all CPUs, in percent.
    pub cpu: f64,
    /// How much it swings around that, from 0 (steady) to 1 (bursty).
    pub swing: f64,
    /// Resident memory, in MiB.
    pub memory: f64,
    pub threads: u32,
    pub nice: i8,
    pub started: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn p(
    pid: u32,
    parent: u32,
    name: &'static str,
    user: &'static str,
    command: &'static str,
    icon: &'static str,
    (cpu, swing): (f64, f64),
    memory: f64,
    threads: u32,
    nice: i8,
    started: &'static str,
) -> Process {
    Process {
        pid,
        parent: if parent == 0 { None } else { Some(parent) },
        name,
        user,
        command,
        icon,
        cpu,
        swing,
        memory,
        threads,
        nice,
        started,
    }
}

const FF: &str = "/usr/lib/firefox/firefox -contentproc -isForBrowser -prefsLen 31962 -parentBuildID 20261009 -appDir /usr/lib/firefox/browser";

// One process per line reads as the table it is.
#[rustfmt::skip]
pub const PROCESSES: &[Process] = &[
    p(1, 0, "systemd", "root", "/usr/lib/systemd/systemd --switched-root --system --deserialize=43", lucide::SERVER, (0.1, 0.3), 14.2, 1, 0, "Mon 08:41"),
    p(312, 1, "systemd-journald", "root", "/usr/lib/systemd/systemd-journald", lucide::FILE_TEXT, (0.1, 0.5), 38.6, 1, -1, "Mon 08:41"),
    p(338, 1, "systemd-udevd", "root", "/usr/lib/systemd/systemd-udevd", lucide::USB, (0.0, 0.2), 9.8, 1, 0, "Mon 08:41"),
    p(512, 1, "systemd-resolved", "systemd-resolve", "/usr/lib/systemd/systemd-resolved", lucide::GLOBE, (0.0, 0.4), 11.4, 1, 0, "Mon 08:41"),
    p(514, 1, "systemd-timesyncd", "systemd-timesync", "/usr/lib/systemd/systemd-timesyncd", lucide::CLOCK_3, (0.0, 0.1), 7.6, 2, 0, "Mon 08:41"),
    p(601, 1, "dbus-broker", "dbus", "dbus-broker --log 4 --controller 9 --machine-id 4f1c… --max-bytes 536870912", lucide::MESSAGE_SQUARE, (0.1, 0.5), 5.2, 1, 0, "Mon 08:41"),
    p(640, 1, "NetworkManager", "root", "/usr/bin/NetworkManager --no-daemon", lucide::WIFI, (0.1, 0.6), 21.7, 4, 0, "Mon 08:41"),
    p(655, 1, "bluetoothd", "root", "/usr/lib/bluetooth/bluetoothd", lucide::BLUETOOTH, (0.0, 0.3), 3.9, 1, 0, "Mon 08:41"),
    p(702, 1, "cupsd", "root", "/usr/bin/cupsd -l", lucide::PRINTER, (0.0, 0.2), 9.1, 1, 0, "Mon 08:41"),
    p(730, 1, "sshd", "root", "sshd: /usr/bin/sshd -D [listener] 0 of 10-100 startups", lucide::KEY_ROUND, (0.0, 0.1), 8.4, 1, 0, "Mon 08:41"),
    p(788, 1, "thermald", "root", "/usr/bin/thermald --systemd --dbus-enable --adaptive", lucide::THERMOMETER, (0.1, 0.2), 6.3, 2, 0, "Mon 08:41"),
    p(812, 1, "gdm", "root", "/usr/bin/gdm", lucide::MONITOR, (0.0, 0.1), 7.9, 4, 0, "Mon 08:41"),
    p(1104, 812, "gdm-session-worker", "root", "gdm-session-worker [pam/gdm-password]", lucide::SHIELD, (0.0, 0.1), 9.6, 4, 0, "Mon 08:42"),
    p(1420, 1, "systemd", "maya", "/usr/lib/systemd/systemd --user", lucide::SERVER, (0.0, 0.3), 12.8, 1, 0, "Mon 08:42"),
    p(1498, 1420, "dbus-broker", "maya", "dbus-broker --log 11 --controller 10 --machine-id 4f1c… --max-bytes 100000000000000", lucide::MESSAGE_SQUARE, (0.1, 0.6), 4.7, 1, 0, "Mon 08:42"),
    p(1502, 1420, "pipewire", "maya", "/usr/bin/pipewire", lucide::AUDIO_LINES, (0.6, 0.4), 18.3, 3, -11, "Mon 08:42"),
    p(1503, 1420, "wireplumber", "maya", "/usr/bin/wireplumber", lucide::AUDIO_LINES, (0.2, 0.3), 27.4, 5, -11, "Mon 08:42"),
    p(1504, 1420, "pipewire-pulse", "maya", "/usr/bin/pipewire-pulse", lucide::AUDIO_LINES, (0.3, 0.4), 16.2, 3, -11, "Mon 08:42"),
    p(1630, 1420, "gnome-shell", "maya", "/usr/bin/gnome-shell", lucide::MONITOR, (4.2, 0.6), 612.0, 24, 0, "Mon 08:42"),
    p(1702, 1630, "Xwayland", "maya", "/usr/bin/Xwayland :0 -rootless -noreset -accessx -core -auth /run/user/1000/.mutter-Xwaylandauth.K2W1Q3", lucide::APP_WINDOW, (0.4, 0.5), 88.0, 5, 0, "Mon 08:42"),
    p(1650, 1420, "gvfsd", "maya", "/usr/lib/gvfsd", lucide::FOLDER, (0.0, 0.2), 8.8, 3, 0, "Mon 08:42"),
    p(1720, 1420, "tracker-miner-fs-3", "maya", "/usr/lib/tracker-miner-fs-3", lucide::DATABASE, (0.8, 0.9), 64.3, 6, 19, "Mon 08:42"),
    p(1745, 1420, "gnome-keyring-daemon", "maya", "/usr/bin/gnome-keyring-daemon --foreground --components=pkcs11,secrets --control-directory=/run/user/1000/keyring", lucide::KEY_ROUND, (0.0, 0.1), 9.4, 4, 0, "Mon 08:42"),
    p(2210, 1420, "gnome-terminal-server", "maya", "/usr/lib/gnome-terminal-server", lucide::SQUARE_TERMINAL, (0.6, 0.5), 74.5, 5, 0, "Mon 09:03"),
    p(2241, 2210, "zsh", "maya", "/usr/bin/zsh", lucide::TERMINAL, (0.0, 0.2), 7.1, 1, 0, "Mon 09:03"),
    p(4810, 2241, "cargo", "maya", "cargo build --release -p gallery-blocks-e --example shots", lucide::PACKAGE, (1.2, 0.6), 112.0, 9, 0, "11:26"),
    p(4877, 4810, "rustc", "maya", "rustc --crate-name zgui_ui --edition=2024 crates/zgui-ui/src/lib.rs --crate-type lib -C opt-level=3", lucide::CODE, (8.2, 0.5), 1240.0, 16, 0, "11:27"),
    p(4879, 4810, "rustc", "maya", "rustc --crate-name gallery_kit --edition=2024 crates/gallery-kit/src/lib.rs --crate-type lib -C opt-level=3", lucide::CODE, (6.4, 0.6), 860.0, 14, 0, "11:27"),
    p(4891, 4810, "rustc", "maya", "rustc --crate-name zgui_terminal --edition=2024 crates/zgui-terminal/src/lib.rs --crate-type lib -C opt-level=3", lucide::CODE, (4.9, 0.6), 640.0, 12, 0, "11:27"),
    p(2390, 1420, "firefox", "maya", "/usr/lib/firefox/firefox", lucide::GLOBE, (3.1, 0.7), 742.0, 92, 0, "Mon 09:05"),
    p(2512, 2390, "Isolated Web Co", "maya", FF, lucide::APP_WINDOW, (1.8, 0.8), 412.0, 28, 0, "Mon 09:05"),
    p(2547, 2390, "Isolated Web Co", "maya", FF, lucide::APP_WINDOW, (0.6, 0.6), 288.0, 24, 0, "Mon 10:17"),
    p(2588, 2390, "Isolated Web Co", "maya", FF, lucide::APP_WINDOW, (4.8, 0.5), 536.0, 31, 0, "Tue 14:02"),
    p(2601, 2390, "Web Content", "maya", FF, lucide::APP_WINDOW, (0.0, 0.2), 64.0, 18, 0, "Wed 16:48"),
    p(2630, 2390, "RDD Process", "maya", "/usr/lib/firefox/firefox -contentproc -parentBuildID 20261009 -prefsLen 31962 rdd", lucide::FILM, (0.9, 0.6), 52.0, 10, 0, "Mon 09:05"),
    p(2655, 2390, "Socket Process", "maya", "/usr/lib/firefox/firefox -contentproc -parentBuildID 20261009 -prefsLen 31962 socket", lucide::NETWORK, (0.1, 0.5), 38.0, 8, 0, "Mon 09:05"),
    p(2801, 1420, "code", "maya", "/opt/visual-studio-code/code --enable-features=WaylandWindowDecorations --ozone-platform-hint=auto", lucide::CODE, (1.4, 0.6), 302.0, 38, 0, "Mon 09:11"),
    p(2860, 2801, "code", "maya", "/opt/visual-studio-code/code --type=renderer --enable-crash-reporter --app-path=/opt/visual-studio-code/resources/app", lucide::CODE, (2.2, 0.7), 518.0, 22, 0, "Mon 09:11"),
    p(2871, 2801, "code", "maya", "/opt/visual-studio-code/code --type=gpu-process --enable-crash-reporter --gpu-preferences=WAAAAAAAAAAgAAAEAAAAAAAAAAAAAAAAAABgAAEA", lucide::CPU, (0.7, 0.5), 146.0, 11, 0, "Mon 09:11"),
    p(2933, 2801, "rust-analyzer", "maya", "~/.vscode/extensions/rust-lang.rust-analyzer-0.3.2146-linux-x64/server/rust-analyzer", lucide::CODE, (2.6, 0.8), 1890.0, 22, 0, "Mon 09:12"),
    p(3120, 1420, "spotify", "maya", "/opt/spotify/spotify --enable-features=UseOzonePlatform --ozone-platform=wayland", lucide::MUSIC, (1.1, 0.4), 284.0, 34, 0, "10:02"),
    p(3138, 3120, "spotify", "maya", "/opt/spotify/spotify --type=renderer --lang=en-GB --num-raster-threads=4", lucide::MUSIC, (0.7, 0.4), 196.0, 18, 0, "10:02"),
    p(3302, 1420, "slack", "maya", "/usr/lib/slack/slack --enable-features=WebRTCPipeWireCapturer --startup", lucide::MESSAGE_SQUARE, (0.5, 0.6), 356.0, 41, 0, "Mon 09:20"),
    p(3410, 1420, "nautilus", "maya", "/usr/bin/nautilus --gapplication-service", lucide::FOLDER, (0.0, 0.3), 98.0, 9, 0, "Tue 11:40"),
    p(3522, 1420, "xdg-desktop-portal-gnome", "maya", "/usr/lib/xdg-desktop-portal-gnome", lucide::APP_WINDOW, (0.0, 0.2), 31.0, 6, 0, "Mon 08:42"),
];

/// One mounted file system.
#[derive(Copy, Clone, Debug)]
pub struct Mount {
    pub device: &'static str,
    pub directory: &'static str,
    pub kind: &'static str,
    pub icon: &'static str,
    /// In GB.
    pub total: f64,
    pub used: f64,
    /// Typical read and write rates, in MB/s.
    pub read: f64,
    pub write: f64,
}

#[rustfmt::skip]
pub const MOUNTS: &[Mount] = &[
    Mount { device: "/dev/nvme0n1p2", directory: "/", kind: "ext4", icon: lucide::HARD_DRIVE, total: 105.2, used: 68.9, read: 4.2, write: 9.8 },
    Mount { device: "/dev/nvme0n1p1", directory: "/boot", kind: "vfat", icon: lucide::HARD_DRIVE, total: 1.07, used: 0.31, read: 0.0, write: 0.0 },
    Mount { device: "/dev/nvme0n1p3", directory: "/home", kind: "ext4", icon: lucide::HARD_DRIVE, total: 893.6, used: 802.1, read: 12.6, write: 21.4 },
    Mount { device: "tmpfs", directory: "/tmp", kind: "tmpfs", icon: lucide::MEMORY_STICK, total: 8.24, used: 1.42, read: 0.8, write: 1.6 },
    Mount { device: "/dev/sda1", directory: "/mnt/archive", kind: "btrfs", icon: lucide::DATABASE, total: 3_900.0, used: 3_712.0, read: 0.4, write: 0.0 },
    Mount { device: "/dev/sdb1", directory: "/run/media/maya/KINGSTON", kind: "exfat", icon: lucide::USB, total: 61.9, used: 12.8, read: 0.0, write: 2.1 },
];
