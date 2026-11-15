//! The steps each operation is carried out in, with the commands a partition editor runs for
//! them, so the details log reads like the real thing.

use super::data::DEVICES;
use super::format;
use super::model::{Fs, Op, OpKind, Part};
use super::run::{Planned, Step};

fn step(text: impl Into<String>, command: Option<String>, ms: u64) -> Step {
    Step {
        text: text.into(),
        command,
        ms,
    }
}

fn check_command(fs: Fs, dev: &str) -> Option<String> {
    Some(match fs {
        Fs::Ext4 => format!("e2fsck -f -y -v -C 0 '{dev}'"),
        Fs::Btrfs => format!("btrfs check '{dev}'"),
        Fs::Xfs => format!("xfs_repair -v '{dev}'"),
        Fs::Fat32 => format!("fsck.fat -a -w -v '{dev}'"),
        Fs::Ntfs => format!("ntfsresize -i -f -v '{dev}'"),
        Fs::Swap | Fs::Iso9660 | Fs::Unformatted => return None,
    })
}

fn mkfs_command(fs: Fs, dev: &str, label: &str) -> Option<String> {
    // The label's option, when there is a label.
    let named = |flag: &str| match label {
        "" => String::new(),
        label => format!("{flag} '{label}' "),
    };
    Some(match fs {
        Fs::Ext4 => format!("mkfs.ext4 -F {}'{dev}'", named("-L")),
        Fs::Btrfs => format!("mkfs.btrfs -f {}'{dev}'", named("-L")),
        Fs::Xfs => format!("mkfs.xfs -f {}'{dev}'", named("-L")),
        Fs::Fat32 => format!("mkfs.fat -F32 -v -I {}'{dev}'", named("-n")),
        Fs::Ntfs => format!("mkntfs -Q -v -F {}'{dev}'", named("-L")),
        Fs::Swap => format!("mkswap {}'{dev}'", named("-L")),
        Fs::Iso9660 | Fs::Unformatted => return None,
    })
}

fn resize_command(fs: Fs, dev: &str, size: u64) -> Option<String> {
    Some(match fs {
        Fs::Ext4 => format!("resize2fs -p '{dev}' {size}M"),
        Fs::Btrfs => format!("btrfs filesystem resize 1:{size}m '/tmp/gparted-btrfs'"),
        Fs::Xfs => "xfs_growfs -d '/tmp/gparted-xfs'".to_owned(),
        Fs::Fat32 => format!("fatresize --size {size}M '{dev}'"),
        Fs::Ntfs => format!("ntfsresize -f -s {size}M '{dev}'"),
        Fs::Swap => format!("mkswap '{dev}'"),
        Fs::Iso9660 | Fs::Unformatted => return None,
    })
}

fn label_command(fs: Fs, dev: &str, label: &str) -> Option<String> {
    Some(match fs {
        Fs::Ext4 => format!("e2label '{dev}' '{label}'"),
        Fs::Btrfs => format!("btrfs filesystem label '{dev}' '{label}'"),
        Fs::Xfs => format!("xfs_admin -L '{label}' '{dev}'"),
        Fs::Fat32 => format!("fatlabel '{dev}' '{label}'"),
        Fs::Ntfs => format!("ntfslabel --force '{dev}' '{label}'"),
        Fs::Swap => format!("swaplabel -L '{label}' '{dev}'"),
        Fs::Iso9660 | Fs::Unformatted => return None,
    })
}

/// How `op` is carried out, given the partition it acts on as it is just before it runs.
pub fn plan(op: &Op, part: Option<&Part>) -> Planned {
    let device = &DEVICES[op.device];
    let disk = device.path();
    let steps = match (&op.kind, part) {
        (
            OpKind::Create {
                number,
                start,
                size,
                fs,
                label,
            },
            _,
        ) => {
            let dev = format!("/dev/{}", device.part_name(*number));
            let mut steps = vec![
                step(
                    format!(
                        "create empty partition from {} to {}",
                        format::mib(*start),
                        format::mib(start + size)
                    ),
                    Some(format!(
                        "parted -s '{disk}' unit MiB mkpart primary {start} {}",
                        start + size
                    )),
                    600,
                ),
                step(
                    format!("clear old file system signatures in {dev}"),
                    Some(format!("wipefs -a '{dev}'")),
                    350,
                ),
            ];
            if *fs != Fs::Unformatted {
                steps.push(step(
                    format!("create new {} file system", fs.name()),
                    mkfs_command(*fs, &dev, label),
                    1100,
                ));
            }
            steps
        }
        (OpKind::Delete, Some(p)) => vec![step(
            format!("delete partition {}", p.number),
            Some(format!("parted -s '{disk}' rm {}", p.number)),
            600,
        )],
        (OpKind::Resize { from, to }, Some(p)) => {
            let dev = format!("/dev/{}", device.part_name(p.number));
            let mut steps = vec![
                step(format!("calibrate {dev}"), None, 300),
                step(
                    format!("check file system on {dev} for errors and (if possible) fix them"),
                    check_command(p.fs, &dev),
                    900,
                ),
            ];
            if to.1 < from.1 {
                steps.push(step(
                    "shrink file system",
                    resize_command(p.fs, &dev, to.1),
                    1500,
                ));
            }
            if to.0 != from.0 {
                steps.push(step(
                    format!(
                        "move file system to the {}, copying {} of data",
                        if to.0 < from.0 { "left" } else { "right" },
                        format::size(p.used)
                    ),
                    None,
                    2400,
                ));
            }
            let boundaries = match to.1.cmp(&from.1) {
                core::cmp::Ordering::Less => format!(
                    "shrink partition from {} to {}",
                    format::size(from.1),
                    format::size(to.1)
                ),
                core::cmp::Ordering::Greater => format!(
                    "grow partition from {} to {}",
                    format::size(from.1),
                    format::size(to.1)
                ),
                core::cmp::Ordering::Equal => format!(
                    "move partition to {} – {}",
                    format::mib(to.0),
                    format::mib(to.0 + to.1)
                ),
            };
            steps.push(step(
                boundaries,
                Some(format!(
                    "parted -s '{disk}' unit MiB resizepart {} {}",
                    p.number,
                    to.0 + to.1
                )),
                450,
            ));
            if to.1 > from.1 {
                steps.push(step(
                    "grow file system to fill the partition",
                    resize_command(p.fs, &dev, to.1),
                    1200,
                ));
            }
            steps
        }
        (OpKind::Format { fs }, Some(p)) => {
            let dev = format!("/dev/{}", device.part_name(p.number));
            let mut steps = vec![step(
                format!("clear old file system signatures in {dev}"),
                Some(format!("wipefs -a '{dev}'")),
                350,
            )];
            if *fs != Fs::Unformatted {
                steps.push(step(
                    format!("create new {} file system", fs.name()),
                    mkfs_command(*fs, &dev, &p.label),
                    1100,
                ));
            }
            steps
        }
        (OpKind::Label { label }, Some(p)) => {
            let dev = format!("/dev/{}", device.part_name(p.number));
            vec![step(
                format!("set file system label to “{label}” on {dev}"),
                label_command(p.fs, &dev, label),
                450,
            )]
        }
        (OpKind::Check, Some(p)) => {
            let dev = format!("/dev/{}", device.part_name(p.number));
            vec![
                step(format!("calibrate {dev}"), None, 300),
                step(
                    format!("check file system on {dev} for errors and (if possible) fix them"),
                    check_command(p.fs, &dev),
                    1600,
                ),
                step(
                    "grow file system to fill the partition",
                    resize_command(p.fs, &dev, p.size),
                    700,
                ),
            ]
        }
        (_, None) => Vec::new(),
    };
    Planned {
        title: op.title.clone(),
        steps,
    }
}
