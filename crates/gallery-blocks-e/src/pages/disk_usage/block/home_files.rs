//! The home folder's own files: documents, downloads, music, pictures and videos.

use super::builder::{Builder, GB, KB, MB};
use super::kind::Kind;

#[rustfmt::skip]
const CHAPTERS: &[&str] = &[
    "introduction", "background", "related-work", "method", "experiments", "results",
    "discussion", "conclusion", "appendix-a", "appendix-b",
];

#[rustfmt::skip]
const WORK: &[&str] = &[
    "Q3 roadmap", "Onboarding", "Incident review", "Architecture", "Hiring plan", "Budget 2025",
    "Design review", "Retro notes",
];

const DOWNLOADS: &[(&str, f64, Kind)] = &[
    ("ubuntu-24.04.1-desktop-amd64.iso", 6.1 * GB, Kind::Archive),
    ("Win11_23H2_English_x64v2.iso", 6.6 * GB, Kind::Archive),
    (
        "Fedora-Workstation-Live-x86_64-41.iso",
        2.3 * GB,
        Kind::Archive,
    ),
    ("archlinux-2024.10.01-x86_64.iso", 1.2 * GB, Kind::Archive),
    ("debian-12.7.0-amd64-netinst.iso", 661.0 * MB, Kind::Archive),
    (
        "nixos-gnome-24.05-x86_64-linux.iso",
        2.5 * GB,
        Kind::Archive,
    ),
    ("DaVinci_Resolve_19.0.2_Linux.zip", 3.1 * GB, Kind::Archive),
    ("blender-4.2.2-linux-x64.tar.xz", 340.0 * MB, Kind::Archive),
    (
        "jetbrains-toolbox-2.4.2.32922.tar.gz",
        92.0 * MB,
        Kind::Archive,
    ),
    ("Obsidian-1.6.7.AppImage", 128.0 * MB, Kind::App),
    ("steam_latest.deb", 4.1 * MB, Kind::Archive),
    ("dataset-coco-val2017.zip", 816.0 * MB, Kind::Archive),
    (
        "LibreOffice_24.8.2_Linux_x86-64_rpm.tar.gz",
        230.0 * MB,
        Kind::Archive,
    ),
    (
        "android-studio-2024.2.1.11-linux.tar.gz",
        1.2 * GB,
        Kind::Archive,
    ),
    ("Iceland-trip-shared.zip", 1.8 * GB, Kind::Archive),
];

const LIBRARY: &[(&str, [&str; 2])] = &[
    ("Bonobo", ["Migration", "Fragments"]),
    ("Khruangbin", ["Con Todo El Mundo", "Mordechai"]),
    ("Nils Frahm", ["All Melody", "Spaces"]),
    ("Radiohead", ["In Rainbows", "OK Computer"]),
    ("Fleetwood Mac", ["Rumours", "Tusk"]),
    ("Daft Punk", ["Discovery", "Random Access Memories"]),
    ("Bon Iver", ["22, A Million", "For Emma, Forever Ago"]),
    ("Tycho", ["Dive", "Awake"]),
];

#[rustfmt::skip]
const TRACKS: &[&str] = &[
    "Intro", "Kiara", "Cirrus", "Nude", "Dreams", "Awake", "Says", "Holocene", "Weird Fishes",
    "Digital Love", "Montana", "Maria También", "Kerala", "Ritual", "Landfall", "Reckoner",
];

#[rustfmt::skip]
const WALLPAPERS: &[&str] = &[
    "fjord.jpg", "dune.jpg", "aurora.png", "cityscape.jpg", "nebula.png", "forest-mist.jpg",
    "glacier.jpg", "tokyo-night.png", "salt-flats.jpg", "monsoon.jpg", "lighthouse.png",
    "redwoods.jpg", "atoll.jpg", "basalt.png",
];

pub fn documents(b: &mut Builder) {
    b.dir("Documents", |b| {
        b.dir("Taxes", |b| {
            for year in 2019..=2023 {
                b.dir(year.to_string(), |b| {
                    for form in ["W-2", "1099-INT", "1040", "receipts"] {
                        let size = b.rng.size(80.0 * KB, 6.0 * MB) as f64;
                        b.file(format!("{form}.pdf"), size, Kind::Document);
                    }
                });
            }
        });
        b.dir("Thesis", |b| {
            for (i, chapter) in CHAPTERS.iter().enumerate() {
                let size = b.rng.size(4.0 * KB, 60.0 * KB) as f64;
                b.file(format!("{:02}-{chapter}.tex", i + 1), size, Kind::Code);
            }
            b.dir("figures", |b| {
                b.many(22, 120.0 * KB, 18.0 * MB, Kind::Image, |r, i| {
                    let figure = r.pick(&["pipeline", "loss", "ablation", "samples", "attention"]);
                    format!(
                        "fig{:02}-{figure}.{}",
                        i + 1,
                        r.pick(&["pdf", "png", "svg"])
                    )
                });
            });
            b.file("thesis.pdf", 38.0 * MB, Kind::Document);
            b.file("references.bib", 210.0 * KB, Kind::Document);
            b.dir("build", |b| b.rest(42, 140.0 * MB, Kind::Build));
        });
        b.dir("Work", |b| {
            b.many(
                WORK.len() * 3,
                30.0 * KB,
                40.0 * MB,
                Kind::Document,
                |r, i| {
                    let ext = r.pick(&["pdf", "docx", "odt", "xlsx", "pptx"]);
                    format!(
                        "{} {}.{ext}",
                        WORK[i % WORK.len()],
                        ["v1", "v2", "final"][i / WORK.len()]
                    )
                },
            );
        });
        b.dir("Scans", |b| {
            b.many(20, 900.0 * KB, 24.0 * MB, Kind::Document, |r, i| {
                format!("scan-{:04}-{}.pdf", 2021 + i % 4, r.hex(4))
            });
        });
        b.file("passport.pdf", 2.2 * MB, Kind::Document);
        b.file("lease-2024.pdf", 1.4 * MB, Kind::Document);
    });
}

pub fn downloads(b: &mut Builder) {
    b.dir("Downloads", |b| {
        b.files(DOWNLOADS);
        b.many(16, 60.0 * KB, 30.0 * MB, Kind::Document, |r, _| {
            let name = r.pick(&["invoice", "boarding-pass", "manual", "receipt", "statement"]);
            format!("{name}-{}.pdf", r.hex(6))
        });
        b.many(9, 300.0 * KB, 9.0 * MB, Kind::Image, |r, _| {
            format!("{}.{}", r.hex(10), r.pick(&["jpg", "png", "webp"]))
        });
    });
}

pub fn music(b: &mut Builder) {
    b.dir("Music", |b| {
        for &(artist, albums) in LIBRARY {
            b.dir(artist, |b| {
                for album in albums {
                    b.dir(album, |b| {
                        let tracks = 8 + b.rng.below(5);
                        b.many(tracks, 18.0 * MB, 64.0 * MB, Kind::Audio, |r, i| {
                            let title = r.pick(TRACKS);
                            format!("{:02} {title}.flac", i + 1)
                        });
                        b.file("cover.jpg", 1.2 * MB, Kind::Image);
                    });
                }
            });
        }
        b.dir("Podcasts", |b| {
            b.many(14, 40.0 * MB, 140.0 * MB, Kind::Audio, |r, i| {
                let show = r.pick(&[
                    "oxide-and-friends",
                    "rustacean-station",
                    "syntax",
                    "hard-fork",
                ]);
                format!("{show}-ep{}.mp3", 120 + i)
            });
        });
    });
}

pub fn pictures(b: &mut Builder) {
    b.dir("Pictures", |b| {
        b.dir("Photos", |b| {
            for year in 2019..=2024 {
                b.dir(year.to_string(), |b| {
                    let months = ["01", "03", "04", "06", "07", "08", "10", "12"];
                    for month in months.iter().take(3 + b.rng.below(3)) {
                        b.dir(format!("{year}-{month}"), |b| {
                            let photos = 6 + b.rng.below(7);
                            b.many(photos, 2.4 * MB, 9.0 * MB, Kind::Image, |r, i| {
                                let ext = r.pick(&["JPG", "HEIC", "JPG"]);
                                format!("IMG_{:04}.{ext}", 1000 + i * 7 + r.below(6))
                            });
                            if year >= 2022 {
                                let raws = 2 + b.rng.below(4);
                                b.many(raws, 22.0 * MB, 34.0 * MB, Kind::Image, |r, i| {
                                    format!("_MG_{:04}.CR3", 4000 + i * 3 + r.below(3))
                                });
                            }
                            b.some_sized((60.0, 420.0), (0.6 * GB, 3.2 * GB), Kind::Image);
                        });
                    }
                });
            }
        });
        b.dir("Screenshots", |b| {
            b.many(36, 300.0 * KB, 6.0 * MB, Kind::Image, |r, i| {
                format!(
                    "Screenshot from 2024-{:02}-{:02} {:02}-{:02}-{:02}.png",
                    1 + i % 10,
                    1 + r.below(28),
                    8 + r.below(12),
                    r.below(60),
                    r.below(60)
                )
            });
        });
        b.dir("Wallpapers", |b| {
            for name in WALLPAPERS {
                let size = b.rng.size(2.0 * MB, 24.0 * MB) as f64;
                b.file(*name, size, Kind::Image);
            }
        });
        b.dir("Darktable", |b| {
            b.file("library.db", 410.0 * MB, Kind::Other);
            b.dir("mipmaps-c8a4e2", |b| b.rest(12_440, 3.6 * GB, Kind::Cache));
        });
    });
}

pub fn videos(b: &mut Builder) {
    b.dir("Videos", |b| {
        b.dir("Iceland 2024", |b| {
            b.many(22, 900.0 * MB, 6.4 * GB, Kind::Video, |_, i| {
                format!("C{:04}.MP4", 211 + i)
            });
            b.file("Iceland 2024 - final.mp4", 3.8 * GB, Kind::Video);
        });
        b.dir("OBS", |b| {
            b.many(12, 1.2 * GB, 8.0 * GB, Kind::Video, |r, i| {
                format!(
                    "2024-{:02}-{:02} {:02}-{:02}-{:02}.mkv",
                    3 + i % 8,
                    1 + r.below(28),
                    18 + r.below(5),
                    r.below(60),
                    r.below(60)
                )
            });
        });
        b.dir("Screencasts", |b| {
            b.many(18, 30.0 * MB, 900.0 * MB, Kind::Video, |r, i| {
                let topic = r.pick(&["bug-repro", "demo-flow", "design-walkthrough", "pairing"]);
                format!("{topic}-{:02}.webm", i + 1)
            });
        });
        b.dir("Movies", |b| {
            b.files(&[
                ("Blade Runner 2049 (2017).mkv", 17.8 * GB, Kind::Video),
                ("Arrival (2016).mkv", 9.4 * GB, Kind::Video),
                ("Spirited Away (2001).mkv", 6.2 * GB, Kind::Video),
                ("Dune Part Two (2024).mkv", 21.3 * GB, Kind::Video),
            ]);
        });
        b.dir("Courses", |b| {
            b.dir("Computer Graphics from Scratch", |b| {
                b.many(16, 180.0 * MB, 620.0 * MB, Kind::Video, |_, i| {
                    format!("Lecture {:02}.mp4", i + 1)
                });
            });
        });
    });
}
