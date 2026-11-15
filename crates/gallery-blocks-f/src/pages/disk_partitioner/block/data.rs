//! The machine: a laptop booted from an installer stick, with its system disk and a second
//! drive left unmounted, and the stick itself in use.

use super::model::{Bus, Device, Fs, Part, Smart, Table};

pub const DEVICES: [Device; 3] = [
    Device {
        name: "nvme0n1",
        model: "Samsung SSD 980 PRO 1TB",
        bus: Bus::Nvme,
        link: "NVMe · PCIe 4.0 x4",
        serial: "S5GXNF0R614385K",
        bytes: 1_000_204_886_016,
        size: 953_869,
        table: Table::Gpt,
        smart: Smart::Good,
        smart_note: "SMART passed · 2% worn · 41 °C",
    },
    Device {
        name: "sda",
        model: "WDC WD20EZBX-00AYRA0",
        bus: Bus::Sata,
        link: "SATA 6 Gb/s · 7200 rpm",
        serial: "WD-WX42D71NPL3H",
        bytes: 2_000_398_934_016,
        size: 1_907_729,
        table: Table::Gpt,
        smart: Smart::Warning,
        smart_note: "SMART warning · 8 reallocated sectors",
    },
    Device {
        name: "sdb",
        model: "SanDisk Ultra Fit",
        bus: Bus::Usb,
        link: "USB 3.2 Gen 1",
        serial: "4C530001170519118472",
        bytes: 64_023_183_360,
        size: 61_057,
        table: Table::Msdos,
        smart: Smart::Unavailable,
        smart_note: "SMART not supported over USB",
    },
];

/// One partition as it is on disk when the block opens.
struct Seed {
    device: usize,
    number: u32,
    start: u64,
    size: u64,
    used: u64,
    fs: Fs,
    label: &'static str,
    mount_point: &'static str,
    mounted: bool,
    flags: &'static str,
}

const SEEDS: [Seed; 8] = [
    Seed {
        device: 0,
        number: 1,
        start: 1,
        size: 512,
        used: 63,
        fs: Fs::Fat32,
        label: "EFI",
        mount_point: "/mnt/boot",
        mounted: false,
        flags: "boot, esp",
    },
    Seed {
        device: 0,
        number: 2,
        start: 513,
        size: 102_400,
        used: 39_874,
        fs: Fs::Ext4,
        label: "arch-root",
        mount_point: "/mnt",
        mounted: false,
        flags: "",
    },
    Seed {
        device: 0,
        number: 3,
        start: 102_913,
        size: 778_240,
        used: 431_206,
        fs: Fs::Btrfs,
        label: "home",
        mount_point: "/mnt/home",
        mounted: false,
        flags: "",
    },
    Seed {
        device: 0,
        number: 4,
        start: 937_484,
        size: 16_384,
        used: 0,
        fs: Fs::Swap,
        label: "swap",
        mount_point: "[SWAP]",
        mounted: true,
        flags: "swap",
    },
    Seed {
        device: 1,
        number: 1,
        start: 1,
        size: 614_400,
        used: 402_977,
        fs: Fs::Ntfs,
        label: "Windows",
        mount_point: "/mnt/windows",
        mounted: false,
        flags: "msftdata",
    },
    Seed {
        device: 1,
        number: 2,
        start: 614_401,
        size: 1_048_576,
        used: 718_233,
        fs: Fs::Xfs,
        label: "media",
        mount_point: "/mnt/media",
        mounted: false,
        flags: "",
    },
    Seed {
        device: 2,
        number: 1,
        start: 1,
        size: 1_186,
        used: 1_186,
        fs: Fs::Iso9660,
        label: "ARCH_202610",
        mount_point: "/run/archiso/bootmnt",
        mounted: true,
        flags: "boot",
    },
    Seed {
        device: 2,
        number: 2,
        start: 1_187,
        size: 8_192,
        used: 1_743,
        fs: Fs::Ext4,
        label: "cow_space",
        mount_point: "/run/archiso/cowspace",
        mounted: true,
        flags: "",
    },
];

/// The partitions as the block opens, numbered from 1 in disk order.
pub fn initial_parts() -> Vec<Part> {
    SEEDS
        .iter()
        .zip(1..)
        .map(|(s, id)| Part {
            id,
            device: s.device,
            number: s.number,
            start: s.start,
            size: s.size,
            used: s.used,
            fs: s.fs,
            label: s.label.to_owned(),
            mount_point: s.mount_point.to_owned(),
            mounted: s.mounted,
            flags: s.flags,
            pending: false,
            fresh: false,
        })
        .collect()
}
