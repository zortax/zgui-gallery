//! The two other volumes: a media and backup drive, and an external SSD of camera footage.

use super::builder::{Builder, GB, KB, MB};
use super::kind::Kind;
use super::tree::Tree;

const MOVIES: &[(&str, f64)] = &[
    ("2001 A Space Odyssey (1968)", 38.2),
    ("Alien (1979)", 31.4),
    ("Apocalypse Now (1979)", 44.1),
    ("Before Sunrise (1995)", 18.9),
    ("Children of Men (2006)", 29.6),
    ("Columbus (2017)", 14.2),
    ("Drive (2011)", 24.8),
    ("Ex Machina (2014)", 22.0),
    ("Heat (1995)", 41.7),
    ("In the Mood for Love (2000)", 21.3),
    ("Interstellar (2014)", 58.4),
    ("Lost in Translation (2003)", 19.5),
    ("Mad Max Fury Road (2015)", 36.9),
    ("Moon (2009)", 16.1),
    ("No Country for Old Men (2007)", 27.7),
    ("Parasite (2019)", 25.2),
    ("Princess Mononoke (1997)", 23.6),
    ("Sicario (2015)", 28.3),
    ("Stalker (1979)", 33.0),
    ("The Social Network (2010)", 24.1),
    ("There Will Be Blood (2007)", 34.4),
    ("Whiplash (2014)", 20.6),
];

const SERIES: &[(&str, usize, f64)] = &[
    ("Andor", 2, 4.1),
    ("Severance", 2, 3.6),
    ("The Bear", 3, 1.9),
    ("Dark", 3, 2.7),
    ("Shogun", 1, 4.4),
    ("Chernobyl", 1, 5.2),
];

#[rustfmt::skip]
const PLACES: &[&str] = &[
    "Lisbon", "Dolomites", "Wedding", "Kyoto", "Lofoten", "Studio", "Atacama", "Skye",
];

const GAMES: &[(&str, f64)] = &[
    ("Red Dead Redemption 2", 121.0),
    ("Starfield", 128.0),
    ("Elden Ring", 49.0),
    ("Microsoft Flight Simulator", 172.0),
    ("Forza Horizon 5", 118.0),
];

#[rustfmt::skip]
const DISTROS: &[&str] = &[
    "ubuntu", "fedora", "debian", "opensuse-tumbleweed", "freebsd", "alpine", "openbsd",
    "proxmox-ve",
];

#[rustfmt::skip]
const EXPORTS: &[&str] = &[
    "Faroe Islands - 4K master", "Dolomites - teaser", "Wedding - highlight",
    "Wedding - full ceremony", "Reel 2024",
];

pub fn data() -> Tree {
    let mut b = Builder::new(0xda7a_2024);
    b.dir("Media", |b| {
        b.dir("Movies", |b| {
            for (title, gb) in MOVIES {
                b.dir(*title, |b| {
                    b.file(format!("{title}.mkv"), gb * GB, Kind::Video);
                    b.file(format!("{title}.en.srt"), 110.0 * KB, Kind::Document);
                    b.file("poster.jpg", 640.0 * KB, Kind::Image);
                });
            }
        });
        b.dir("TV", |b| {
            for (show, seasons, gb) in SERIES {
                b.dir(*show, |b| {
                    for season in 1..=*seasons {
                        b.dir(format!("Season {season:02}"), |b| {
                            let episodes = 6 + b.rng.below(5);
                            b.many(
                                episodes,
                                gb * GB * 0.7,
                                gb * GB * 1.3,
                                Kind::Video,
                                |_, e| format!("{show} S{season:02}E{:02}.mkv", e + 1),
                            );
                        });
                    }
                });
            }
        });
        b.dir("Music Archive", |b| {
            for decade in ["1970s", "1980s", "1990s", "2000s", "2010s"] {
                let size = b.rng.size(40.0 * GB, 120.0 * GB) as f64;
                b.dir(decade, |b| b.some(3000.0, 9000.0, size, Kind::Audio));
            }
        });
    });
    b.dir("Photo Archive", |b| {
        for year in 2015..=2023 {
            b.dir(year.to_string(), |b| {
                let shoots = 2 + b.rng.below(3);
                for shoot in 0..shoots {
                    let place = b.rng.pick(PLACES);
                    b.dir(format!("{year}-{:02} {place}", 1 + shoot * 4), |b| {
                        let raws = 14 + b.rng.below(14);
                        b.many(raws, 24.0 * MB, 62.0 * MB, Kind::Image, |r, i| {
                            format!("DSC{:05}.ARW", 1000 + i * 3 + r.below(3))
                        });
                        b.some_sized((80.0, 900.0), (2.0 * GB, 18.0 * GB), Kind::Image);
                    });
                }
            });
        }
        b.file("lightroom-catalog.lrcat", 2.6 * GB, Kind::Other);
        b.dir("lightroom-catalog Previews.lrdata", |b| {
            b.rest(48_210, 22.0 * GB, Kind::Cache)
        });
    });
    b.dir("Backups", |b| {
        b.dir("borg-laptop", |b| {
            b.dir("data", |b| {
                for segment in 0..18 {
                    b.dir(segment.to_string(), |b| {
                        let size = b.rng.size(6.0 * GB, 24.0 * GB) as f64;
                        b.some(40.0, 600.0, size, Kind::Archive);
                    });
                }
            });
            b.file("index.4182", 1.4 * GB, Kind::Archive);
            b.file("hints.4182", 9.0 * MB, Kind::Archive);
        });
        b.dir("Phone", |b| {
            b.file("pixel-8-2024-09-30.tar.zst", 62.0 * GB, Kind::Archive);
            b.file("pixel-6-2023-04-02.tar.zst", 41.0 * GB, Kind::Archive);
        });
        b.dir("Old laptop", |b| {
            b.file("thinkpad-x1-home.img", 212.0 * GB, Kind::Archive)
        });
    });
    b.dir("SteamLibrary", |b| {
        b.dir("steamapps", |b| {
            b.dir("common", |b| {
                for &(game, gb) in GAMES {
                    b.dir(game, |b| {
                        for part in 0..8 {
                            let size = b.rng.size(gb * GB * 0.06, gb * GB * 0.16) as f64;
                            b.file(format!("data{part:02}.pak"), size, Kind::App);
                        }
                        b.some(400.0, 8000.0, gb * GB * 0.12, Kind::App);
                    });
                }
            });
            b.dir("shadercache", |b| b.rest(1_840, 9.4 * GB, Kind::Cache));
        });
    });
    b.dir("VMs", |b| {
        b.files(&[
            ("macOS-Sonoma.qcow2", 84.0 * GB, Kind::Archive),
            ("windows-server-2022.vhdx", 64.0 * GB, Kind::Archive),
            ("kali-2024.3.qcow2", 28.0 * GB, Kind::Archive),
            ("haiku-r1b5.vdi", 6.0 * GB, Kind::Archive),
        ]);
    });
    b.dir("ISO", |b| {
        b.many(14, 600.0 * MB, 6.8 * GB, Kind::Archive, |r, i| {
            let distro = r.pick(DISTROS);
            format!("{distro}-{}.{}-amd64.iso", 10 + i, r.below(10))
        });
    });
    b.dir("lost+found", |_| {});
    b.finish("/mnt/data")
}

pub fn external() -> Tree {
    let mut b = Builder::new(0x7e57_55d7);
    b.dir("Footage", |b| {
        for (trip, cards) in [
            ("2024-09 Faroe Islands", 4),
            ("2024-06 Dolomites", 3),
            ("2024-03 Wedding Ana & Joe", 3),
        ] {
            b.dir(trip, |b| {
                for card in 1..=cards {
                    let reel = format!("A{card:03}_{}", b.rng.hex(4).to_uppercase());
                    b.dir(reel, |b| {
                        let clips = 8 + b.rng.below(8);
                        b.many(clips, 1.2 * GB, 7.5 * GB, Kind::Video, |r, i| {
                            format!("A{card:03}_C{:03}_{}.braw", i + 1, r.hex(6).to_uppercase())
                        });
                    });
                }
                b.dir("Audio", |b| {
                    b.many(8, 80.0 * MB, 900.0 * MB, Kind::Audio, |_, i| {
                        format!("ZOOM{:04}.WAV", 10 + i)
                    });
                });
            });
        }
    });
    b.dir("Proxies", |b| {
        for trip in ["Faroe Islands", "Dolomites", "Wedding"] {
            let size = b.rng.size(18.0 * GB, 40.0 * GB) as f64;
            b.dir(trip, |b| b.some(60.0, 140.0, size, Kind::Video));
        }
    });
    b.dir("Resolve", |b| {
        b.dir("CacheClip", |b| {
            for project in ["Faroe Islands", "Dolomites", "Wedding"] {
                let size = b.rng.size(20.0 * GB, 70.0 * GB) as f64;
                b.dir(project, |b| b.some(400.0, 4000.0, size, Kind::Cache));
            }
        });
        b.dir("Gallery", |b| b.rest(240, 1.2 * GB, Kind::Image));
        b.dir(".gallery", |b| b.rest(80, 140.0 * MB, Kind::Cache));
        b.dir("Project Backups", |b| {
            b.many(12, 30.0 * MB, 180.0 * MB, Kind::Archive, |r, i| {
                let edit = r.pick(&["faroe-edit", "dolomites-cut", "wedding-film"]);
                format!("{edit}-{:02}.drp", i + 1)
            });
        });
    });
    b.dir("Exports", |b| {
        b.many(12, 600.0 * MB, 14.0 * GB, Kind::Video, |r, i| {
            let name = r.pick(EXPORTS);
            format!("{name} v{}.mov", i + 1)
        });
    });
    b.dir("Archive", |b| {
        b.many(8, 4.0 * GB, 40.0 * GB, Kind::Archive, |r, i| {
            let name = r.pick(&["client-footage", "project-archive", "raw-backup"]);
            format!("{name}-{}.zip", 2019 + i)
        });
    });
    b.dir("SFX Library", |b| {
        for pack in ["Ambiences", "Foley", "Whooshes", "Nature"] {
            let size = b.rng.size(2.0 * GB, 9.0 * GB) as f64;
            b.dir(pack, |b| b.some(400.0, 2400.0, size, Kind::Audio));
        }
    });
    b.dir(".Trashes", |b| {
        b.file("._render-test.mov", 7.4 * GB, Kind::Video)
    });
    b.finish("/run/media/maya/T7")
}
