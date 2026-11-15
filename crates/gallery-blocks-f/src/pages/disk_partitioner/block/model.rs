//! What the partitioner works on: devices, their partitions, the gaps between them, and the
//! operations queued against them. Every size is in MiB, which is also the alignment.

pub use super::fs::Fs;

/// How a device is attached, which picks its icon.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Bus {
    Nvme,
    Sata,
    Usb,
}

/// What the drive's own health report says.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Smart {
    Good,
    Warning,
    Unavailable,
}

impl Smart {
    pub fn slug(self) -> &'static str {
        match self {
            Self::Good => "good",
            Self::Warning => "warning",
            Self::Unavailable => "unavailable",
        }
    }
}

/// The partition table on a device.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Table {
    Gpt,
    Msdos,
}

impl Table {
    pub fn name(self) -> &'static str {
        match self {
            Self::Gpt => "gpt",
            Self::Msdos => "msdos",
        }
    }
}

/// One disk.
#[derive(Copy, Clone, Debug)]
pub struct Device {
    /// The kernel's name for it: `nvme0n1`, `sda`.
    pub name: &'static str,
    pub model: &'static str,
    pub bus: Bus,
    /// How it is connected, for the header: `NVMe · PCIe 4.0 x4`.
    pub link: &'static str,
    pub serial: &'static str,
    pub bytes: u64,
    /// The whole device in MiB.
    pub size: u64,
    pub table: Table,
    pub smart: Smart,
    /// What the health report says, in a few words.
    pub smart_note: &'static str,
}

impl Device {
    pub fn path(&self) -> String {
        format!("/dev/{}", self.name)
    }

    /// The path of its partition `number`: `nvme0n1p3`, but `sda3`.
    pub fn part_name(&self, number: u32) -> String {
        match self.bus {
            Bus::Nvme => format!("{}p{number}", self.name),
            _ => format!("{}{number}", self.name),
        }
    }

    /// The first and one past the last MiB partitions may use. The first MiB holds the table
    /// (and keeps partitions aligned); GPT keeps a backup copy in the last.
    pub fn usable(&self) -> (u64, u64) {
        match self.table {
            Table::Gpt => (1, self.size - 1),
            Table::Msdos => (1, self.size),
        }
    }
}

/// One partition, as it is on disk or as the pending operations will leave it.
#[derive(Clone, PartialEq, Debug)]
pub struct Part {
    pub id: u32,
    pub device: usize,
    pub number: u32,
    pub start: u64,
    pub size: u64,
    pub used: u64,
    pub fs: Fs,
    pub label: String,
    /// Where it is (or would be) mounted.
    pub mount_point: String,
    /// Mounted, or for swap, in use. Only applied partitions can be.
    pub mounted: bool,
    pub flags: &'static str,
    /// Touched by a pending operation.
    pub pending: bool,
    /// Made by a pending operation, so it does not exist yet.
    pub fresh: bool,
}

impl Part {
    pub fn end(&self) -> u64 {
        self.start + self.size
    }

    /// Whether the live session runs from it, which keeps it mounted.
    pub fn runs_session(&self) -> bool {
        self.mount_point.starts_with("/run/archiso/")
    }
}

/// Which piece of a device bar something is: a partition, or the free space after one (or at
/// the start of the disk, `after == 0`). The key stays the same while a boundary is dragged.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum SegKey {
    Part(u32),
    Free { device: usize, after: u32 },
}

/// A piece of a device bar, partition or free space, in disk order.
#[derive(Clone, PartialEq, Debug)]
pub struct Seg {
    pub key: SegKey,
    pub start: u64,
    pub size: u64,
    pub part: Option<Part>,
}

impl Seg {
    pub fn end(&self) -> u64 {
        self.start + self.size
    }
}

/// What a queued operation will do.
#[derive(Clone, PartialEq, Debug)]
pub enum OpKind {
    Create {
        number: u32,
        start: u64,
        size: u64,
        fs: Fs,
        label: String,
    },
    Delete,
    Resize {
        from: (u64, u64),
        to: (u64, u64),
    },
    Format {
        fs: Fs,
    },
    Label {
        label: String,
    },
    Check,
}

/// One pending operation on one partition (for Create, the partition it makes).
#[derive(Clone, PartialEq, Debug)]
pub struct Op {
    pub id: u32,
    pub device: usize,
    pub part: u32,
    pub kind: OpKind,
    /// The partition's path and what it was when the operation was queued, for the list.
    pub title: String,
}
