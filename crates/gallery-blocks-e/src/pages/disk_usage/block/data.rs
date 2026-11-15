use gallery_kit::icons::lucide;

use super::home::home;
use super::media::{data, external};
use super::tree::Tree;

/// A disk the start screen offers to scan.
pub struct Volume {
    pub name: &'static str,
    pub device: &'static str,
    pub icon: &'static str,
    /// What the style sheet keys its tile colour on.
    pub tone: &'static str,
    pub capacity: u64,
    /// Space in use outside the folder the scan walks: other users, the file system's own.
    pub elsewhere: u64,
    pub build: fn() -> Tree,
}

pub const VOLUMES: [Volume; 3] = [
    Volume {
        name: "Home",
        device: "Samsung 990 PRO · NVMe · btrfs",
        icon: lucide::HARD_DRIVE,
        tone: "internal",
        capacity: 1_000_204_886_016,
        elsewhere: 7_412_000_000,
        build: home,
    },
    Volume {
        name: "Data",
        device: "WD Red Plus 4 TB · SATA · ext4",
        icon: lucide::DATABASE,
        tone: "data",
        capacity: 4_000_787_030_016,
        elsewhere: 61_380_000_000,
        build: data,
    },
    Volume {
        name: "Samsung T7",
        device: "External SSD · USB 3.2 · exFAT",
        icon: lucide::USB,
        tone: "external",
        capacity: 1_000_204_886_016,
        elsewhere: 210_000_000,
        build: external,
    },
];
