//! The file systems a partition can hold, and what each can do.

/// A file system a partition can hold.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Fs {
    Fat32,
    Ext4,
    Btrfs,
    Xfs,
    Ntfs,
    Swap,
    Iso9660,
    Unformatted,
}

impl Fs {
    /// What New and Format as offer, in the order they offer it.
    pub const CHOICES: [Self; 7] = [
        Self::Ext4,
        Self::Btrfs,
        Self::Xfs,
        Self::Fat32,
        Self::Ntfs,
        Self::Swap,
        Self::Unformatted,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Fat32 => "fat32",
            Self::Ext4 => "ext4",
            Self::Btrfs => "btrfs",
            Self::Xfs => "xfs",
            Self::Ntfs => "ntfs",
            Self::Swap => "linux-swap",
            Self::Iso9660 => "iso9660",
            Self::Unformatted => "unformatted",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::CHOICES
            .into_iter()
            .chain([Self::Iso9660])
            .find(|fs| fs.name() == name)
    }

    /// The value of `data-fs`, which the style sheet colours.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Swap => "swap",
            other => other.name(),
        }
    }

    /// The longest label the file system stores, in characters; 0 when it has none.
    pub fn label_max(self) -> usize {
        match self {
            Self::Fat32 => 11,
            Self::Ext4 => 16,
            Self::Btrfs => 255,
            Self::Xfs => 12,
            Self::Ntfs => 128,
            Self::Swap => 15,
            Self::Iso9660 => 32,
            Self::Unformatted => 0,
        }
    }

    pub fn can_shrink(self) -> bool {
        !matches!(self, Self::Xfs | Self::Iso9660)
    }

    pub fn can_grow(self) -> bool {
        self != Self::Iso9660
    }

    /// Whether it holds files, so that it has used space and can be mounted and checked.
    pub fn holds_files(self) -> bool {
        !matches!(self, Self::Swap | Self::Unformatted)
    }

    /// The space a freshly made file system takes before anything is written to it.
    pub fn overhead(self, size: u64) -> u64 {
        match self {
            Self::Ext4 => size / 60 + 16,
            Self::Btrfs => size / 400 + 6,
            Self::Xfs => size / 120 + 8,
            Self::Fat32 => size / 1000 + 1,
            Self::Ntfs => size / 200 + 10,
            Self::Swap | Self::Unformatted | Self::Iso9660 => 0,
        }
        .min(size)
    }
}
