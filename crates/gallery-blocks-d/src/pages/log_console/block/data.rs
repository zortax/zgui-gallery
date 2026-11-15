use gallery_kit::icons::lucide;

/// The machine the journal belongs to.
pub const HOST: &str = "orbit-ws";
pub const BOOT_ID: &str = "3f2a9c41d07e4b8c9a5e61d2b8f0c7a4";
pub const MACHINE_ID: &str = "b1e0c5a7f2d94e3a8c6b0f1d2e3a4b5c";
pub const JOURNAL: &str = "/var/log/journal/b1e0c5a7f2d94e3a8c6b0f1d2e3a4b5c";

/// When the machine booted: Saturday 17 October 2026, 08:12:41.208113 CEST, in microseconds
/// since the Unix epoch and since local midnight. Every line stores its time since boot.
pub const BOOT_EPOCH_US: u64 = 1_792_217_561_208_113;
pub const BOOT_LOCAL_US: u64 = 29_561_208_113;
/// How long the machine has been up when the console opens, in microseconds.
pub const UPTIME_US: u64 = 23_064_000_000;
/// How many lines the journal already holds when the console opens.
pub const SEEDED: usize = 100_000;

/// Which part of the sidebar a source is listed under.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Kind {
    System,
    App,
}

/// One program that writes to the journal, with the fields journald records for it.
pub struct Source {
    /// `SYSLOG_IDENTIFIER`: what the list shows.
    pub name: &'static str,
    pub kind: Kind,
    pub icon: &'static str,
    /// `_SYSTEMD_UNIT`, or for an application `_SYSTEMD_USER_UNIT`. The kernel has none.
    pub unit: Option<&'static str>,
    pub exe: &'static str,
    pub cmdline: &'static str,
    pub uid: u32,
    /// `_TRANSPORT`: how the line reached journald.
    pub transport: &'static str,
    /// `SYSLOG_FACILITY`, as its number and its name.
    pub facility: (u8, &'static str),
    /// The process id, for programs that keep one for the whole boot; sshd forks per session.
    pub pid: u32,
}

impl Source {
    pub fn unit_name(&self) -> &'static str {
        self.unit.unwrap_or(self.name)
    }
}

pub const SOURCES: &[Source] = &[
    Source {
        name: "sshd",
        kind: Kind::System,
        icon: lucide::KEY_ROUND,
        unit: Some("sshd.service"),
        exe: "/usr/bin/sshd",
        cmdline: "sshd: /usr/bin/sshd -D [listener] 0 of 10-100 startups",
        uid: 0,
        transport: "syslog",
        facility: (4, "auth"),
        pid: 1184,
    },
    Source {
        name: "NetworkManager",
        kind: Kind::System,
        icon: lucide::WIFI,
        unit: Some("NetworkManager.service"),
        exe: "/usr/bin/NetworkManager",
        cmdline: "/usr/bin/NetworkManager --no-daemon",
        uid: 0,
        transport: "journal",
        facility: (3, "daemon"),
        pid: 812,
    },
    Source {
        name: "kernel",
        kind: Kind::System,
        icon: lucide::CPU,
        unit: None,
        exe: "",
        cmdline: "",
        uid: 0,
        transport: "kernel",
        facility: (0, "kern"),
        pid: 0,
    },
    Source {
        name: "gnome-shell",
        kind: Kind::System,
        icon: lucide::MONITOR,
        unit: Some("org.gnome.Shell@wayland.service"),
        exe: "/usr/bin/gnome-shell",
        cmdline: "/usr/bin/gnome-shell",
        uid: 1000,
        transport: "journal",
        facility: (3, "daemon"),
        pid: 2147,
    },
    Source {
        name: "systemd",
        kind: Kind::System,
        icon: lucide::POWER,
        unit: Some("init.scope"),
        exe: "/usr/lib/systemd/systemd",
        cmdline: "/sbin/init splash",
        uid: 0,
        transport: "journal",
        facility: (3, "daemon"),
        pid: 1,
    },
    Source {
        name: "dockerd",
        kind: Kind::System,
        icon: lucide::CONTAINER,
        unit: Some("docker.service"),
        exe: "/usr/bin/dockerd",
        cmdline: "/usr/bin/dockerd -H fd:// --containerd=/run/containerd/containerd.sock",
        uid: 0,
        transport: "stdout",
        facility: (3, "daemon"),
        pid: 1391,
    },
    Source {
        name: "firefox",
        kind: Kind::App,
        icon: lucide::GLOBE,
        unit: Some("app-gnome-firefox-4412.scope"),
        exe: "/usr/lib/firefox/firefox",
        cmdline: "/usr/lib/firefox/firefox --name firefox",
        uid: 1000,
        transport: "stdout",
        facility: (3, "daemon"),
        pid: 4412,
    },
    Source {
        name: "code",
        kind: Kind::App,
        icon: lucide::CODE,
        unit: Some("app-gnome-code-5108.scope"),
        exe: "/opt/visual-studio-code/code",
        cmdline: "/opt/visual-studio-code/code --ozone-platform=wayland ~/Projects/orbit",
        uid: 1000,
        transport: "stdout",
        facility: (3, "daemon"),
        pid: 5108,
    },
    Source {
        name: "syncthing",
        kind: Kind::App,
        icon: lucide::FOLDER_SYNC,
        unit: Some("syncthing.service"),
        exe: "/usr/bin/syncthing",
        cmdline: "/usr/bin/syncthing serve --no-browser --no-restart --logflags=0",
        uid: 1000,
        transport: "stdout",
        facility: (3, "daemon"),
        pid: 2290,
    },
];

/// Values the message templates draw from.
pub const USERS: &[&str] = &["jonas", "mara", "deploy", "git"];
pub const INTRUDERS: &[&str] = &[
    "admin", "oracle", "test", "ubuntu", "pi", "postgres", "support",
];
pub const CONTAINERS: &[&str] = &[
    "orbit-api",
    "orbit-db",
    "redis",
    "traefik",
    "grafana",
    "minio",
];
pub const UNITS: &[&str] = &[
    "systemd-tmpfiles-clean.service",
    "fwupd-refresh.service",
    "man-db.service",
    "logrotate.service",
    "pacman-filesdb-refresh.service",
    "shadow.service",
];
pub const FOLDERS: &[&str] = &["Projects", "Photos", "dotfiles", "Documents"];
pub const PEERS: &[&str] = &["7K3QW2D", "MX4P9ZA", "C2JH6TR"];
