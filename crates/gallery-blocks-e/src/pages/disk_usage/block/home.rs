//! The home folder: about two thousand entries, built from a seed.

use super::builder::{Builder, GB, KB, MB};
use super::home_files::{documents, downloads, music, pictures, videos};
use super::kind::Kind;
use super::projects;
use super::tree::Tree;

#[rustfmt::skip]
const FONTS: &[&str] = &[
    "Inter", "JetBrainsMono", "IBMPlexSans", "Recursive", "Iosevka", "Fraunces", "SourceSerif4",
];

#[rustfmt::skip]
const YARN_PACKAGES: &[&str] = &[
    "npm-typescript", "npm-esbuild-linux-x64", "npm-next", "npm-react-dom", "npm-prettier",
    "npm-@swc-core-linux-x64-gnu", "npm-eslint", "npm-sharp", "npm-webpack",
    "npm-@img-sharp-libvips-linux-x64",
];

#[rustfmt::skip]
const CRATE_FILES: &[&str] = &[
    "serde-1.0.210", "syn-2.0.79", "tokio-1.40.0", "wgpu-22.1.0", "naga-22.1.0",
    "windows-sys-0.59.0", "aws-sdk-s3-1.54.0", "regex-automata-0.4.8", "image-0.25.2",
    "rustls-0.23.14", "ring-0.17.8", "gix-0.66.0", "polars-core-0.43.1", "datafusion-42.0.0",
    "arrow-array-53.0.0", "tree-sitter-0.24.3", "skia-bindings-0.78.2", "v8-129.0.0",
    "ffmpeg-sys-next-7.1.0", "openssl-src-300.3.2",
];

#[rustfmt::skip]
const CRATE_SOURCES: &[&str] = &[
    "v8", "skia-bindings", "windows", "aws-sdk-ec2", "polars-ops", "openssl-src",
    "ffmpeg-sys-next", "tree-sitter-cpp", "libz-sys", "ring",
];

#[rustfmt::skip]
const CARGO_TOOLS: &[&str] = &[
    "cargo-nextest", "cargo-watch", "just", "ripgrep", "bacon", "sccache", "cargo-expand",
];

const TOOLCHAINS: &[&str] = &[
    "stable-x86_64-unknown-linux-gnu",
    "nightly-2024-09-28-x86_64-unknown-linux-gnu",
    "1.79.0-x86_64-unknown-linux-gnu",
];

#[rustfmt::skip]
const EXTENSIONS: &[&str] = &[
    "rust-lang.rust-analyzer-0.3.2146-linux-x64", "ms-python.python-2024.16.1",
    "ms-vscode.cpptools-1.22.9-linux-x64", "vadimcn.vscode-lldb-1.11.0",
    "esbenp.prettier-vscode-11.0.0", "dbaeumer.vscode-eslint-3.0.10",
    "tamasfe.even-better-toml-0.19.2", "github.copilot-1.240.0", "ms-toolsai.jupyter-2024.9.1",
    "eamodio.gitlens-15.5.1", "redhat.vscode-yaml-1.15.0", "golang.go-0.42.1",
];

/// Each game's size in gigabytes and its largest files, which hold nine tenths of it.
#[rustfmt::skip]
const GAMES: &[(&str, f64, &[&str])] = &[
    ("Baldurs Gate 3", 123.0, &[
        "Gustav.pak", "Shared.pak", "VirtualTextures.pak", "Textures.pak", "Models.pak",
        "SharedSoundBanks.pak", "Engine.pak", "English.pak",
    ]),
    ("Cyberpunk 2077", 71.0, &[
        "basegame_1_engine.archive", "basegame_2_mainmenu.archive", "basegame_3_nightcity.archive",
        "basegame_4_appearance.archive", "basegame_4_animation.archive", "ep1_1_nightcity.archive",
        "audio_1_general.archive", "lang_en_voice.archive",
    ]),
    ("Counter-Strike Global Offensive", 33.4, &[
        "pak01_000.vpk", "pak01_001.vpk", "pak01_dir.vpk", "de_ancient.vpk", "de_inferno.vpk",
        "libengine2.so",
    ]),
    ("Hades II", 9.6, &["GUI.pkg", "VO.bank", "Music.bank", "Opening.bik"]),
    ("Factorio", 4.1, &["graphics.zip", "space-age.zip", "factorio"]),
    ("Stardew Valley", 0.62, &["Maps.xnb", "Music.xwb", "StardewValley.dll"]),
    ("Proton 9.0", 1.1, &["d3d12.dll", "shell32.dll", "wine.inf"]),
];

const DESKTOP: &[(&str, f64, Kind)] = &[
    ("standup-notes.md", 6.0 * KB, Kind::Document),
    (
        "Screenshot from 2024-10-02 09-14-51.png",
        2.8 * MB,
        Kind::Image,
    ),
    (
        "Screenshot from 2024-10-11 16-40-03.png",
        3.1 * MB,
        Kind::Image,
    ),
    ("invoice-0914.pdf", 220.0 * KB, Kind::Document),
    ("kicad-6.0.11.tar.xz", 980.0 * MB, Kind::Archive),
];

const FLATPAKS: &[(&str, f64)] = &[
    ("org.blender.Blender", 1180.0),
    ("com.obsproject.Studio", 640.0),
    ("org.kde.kdenlive", 520.0),
    ("com.discordapp.Discord", 410.0),
    ("org.gimp.GIMP", 380.0),
    ("md.obsidian.Obsidian", 260.0),
    ("org.inkscape.Inkscape", 310.0),
    ("com.slack.Slack", 330.0),
];

const RUNTIMES: &[(&str, f64)] = &[
    ("org.gnome.Platform", 1.4),
    ("org.kde.Platform", 1.6),
    ("org.freedesktop.Platform", 0.9),
    ("org.freedesktop.Platform.GL.default", 0.6),
    ("org.gnome.Platform.Locale", 0.4),
];

pub fn home() -> Tree {
    let mut b = Builder::new(0x0d15_c0de);
    dot_cache(&mut b);
    toolchains(&mut b);
    b.dir(".local", |b| {
        b.dir("share", |b| {
            steam(b);
            flatpak(b);
            b.dir("containers", |b| {
                b.dir("storage", |b| {
                    b.dir("overlay", |b| {
                        for _ in 0..12 {
                            let layer = b.rng.hex(64);
                            b.dir(layer, |b| {
                                let size = b.rng.size(40.0 * MB, 1.9 * GB) as f64;
                                b.some(200.0, 9000.0, size, Kind::App);
                            });
                        }
                    });
                    b.file("db.sql", 2.4 * MB, Kind::Other);
                });
            });
            b.dir("gnome-boxes", |b| {
                b.dir("images", |b| {
                    b.file("fedora-41-workstation.qcow2", 21.4 * GB, Kind::Archive);
                    b.file("windows-11.qcow2", 27.9 * GB, Kind::Archive);
                    b.file("debian-12.qcow2", 9.2 * GB, Kind::Archive);
                });
            });
            b.dir("Trash", |b| {
                b.dir("files", |b| {
                    b.file("old-render-v2.mov", 2.1 * GB, Kind::Video);
                    b.file("node_modules.bak.tar", 840.0 * MB, Kind::Archive);
                    b.many(16, 40.0 * KB, 60.0 * MB, Kind::Document, |r, i| {
                        let name = r.pick(&["Untitled", "draft", "scan", "notes"]);
                        format!("{name} ({i}).{}", r.pick(&["pdf", "odt", "png", "txt"]))
                    });
                });
                b.dir("info", |b| b.rest(18, 22.0 * KB, Kind::Other));
            });
            b.dir("fonts", |b| {
                b.many(FONTS.len() * 4, 90.0 * KB, 4.0 * MB, Kind::Other, |_, i| {
                    let style = ["Regular", "Bold", "Italic", "Medium"][i % 4];
                    format!("{}-{style}.ttf", FONTS[i / 4])
                });
            });
            b.dir("recently-used.xbel.d", |b| {
                b.rest(40, 380.0 * KB, Kind::Other)
            });
        });
        b.dir("state", |b| b.rest(310, 46.0 * MB, Kind::Other));
    });
    b.dir("Desktop", |b| b.files(DESKTOP));
    documents(&mut b);
    downloads(&mut b);
    music(&mut b);
    pictures(&mut b);
    projects::projects(&mut b);
    videos(&mut b);
    b.finish("/home/maya")
}

fn dot_cache(b: &mut Builder) {
    b.dir(".cache", |b| {
        b.dir("mozilla", |b| {
            b.dir("firefox", |b| {
                b.dir("q3x8m2le.default-release", |b| {
                    b.dir("cache2", |b| {
                        b.dir("entries", |b| {
                            b.many(56, 400.0 * KB, 48.0 * MB, Kind::Cache, |r, _| {
                                r.hex(40).to_uppercase()
                            });
                            b.rest(14_820, 1.1 * GB, Kind::Cache);
                        });
                        b.dir("doomed", |b| b.rest(31, 18.0 * MB, Kind::Cache));
                    });
                    b.dir("startupCache", |b| {
                        b.file("startupCache.8.little", 14.0 * MB, Kind::Cache)
                    });
                    b.dir("thumbnails", |b| b.rest(820, 64.0 * MB, Kind::Cache));
                });
            });
        });
        b.dir("spotify", |b| {
            b.dir("Data", |b| {
                b.many(34, 60.0 * MB, 260.0 * MB, Kind::Cache, |r, _| {
                    format!("{}.file", r.hex(32))
                });
            });
            b.dir("Storage", |b| b.rest(2_410, 1.4 * GB, Kind::Cache));
        });
        b.dir("thumbnails", |b| {
            b.dir("large", |b| b.rest(18_402, 2.6 * GB, Kind::Cache));
            b.dir("normal", |b| b.rest(9_877, 410.0 * MB, Kind::Cache));
            b.dir("x-large", |b| b.rest(1_204, 680.0 * MB, Kind::Cache));
        });
        b.dir("pip", |b| {
            b.dir("http-v2", |b| {
                b.many(24, 3.0 * MB, 720.0 * MB, Kind::Cache, |r, _| {
                    format!("{}.body", r.hex(56))
                });
                b.rest(3_120, 640.0 * MB, Kind::Cache);
            });
        });
        b.dir("yarn", |b| {
            b.dir("v6", |b| {
                b.many(40, 1.0 * MB, 90.0 * MB, Kind::Cache, |r, _| {
                    let package = r.pick(YARN_PACKAGES);
                    format!("{package}-{}-integrity", r.hex(12))
                });
                b.rest(22_904, 1.3 * GB, Kind::Cache);
            });
        });
        b.dir("JetBrains", |b| {
            b.dir("IntelliJIdea2024.2", |b| {
                b.dir("index", |b| b.rest(2_840, 1.9 * GB, Kind::Cache));
                b.dir("caches", |b| {
                    b.file("content.dat", 610.0 * MB, Kind::Cache);
                    b.file("records.dat", 120.0 * MB, Kind::Cache);
                });
                b.dir("log", |b| b.rest(12, 48.0 * MB, Kind::Other));
            });
            b.dir("RustRover2024.2", |b| {
                b.dir("index", |b| b.rest(1_904, 1.2 * GB, Kind::Cache));
                b.dir("caches", |b| b.file("content.dat", 380.0 * MB, Kind::Cache));
            });
        });
        b.dir("go-build", |b| b.rest(6_712, 1.7 * GB, Kind::Build));
        b.dir("mesa_shader_cache", |b| {
            b.many(8, 40.0 * MB, 260.0 * MB, Kind::Cache, |r, _| {
                format!("{}.foz", r.hex(16))
            });
        });
        b.dir("chromium", |b| {
            b.dir("Default", |b| {
                b.dir("Cache", |b| b.rest(4_602, 820.0 * MB, Kind::Cache));
                b.dir("Code Cache", |b| b.rest(1_380, 210.0 * MB, Kind::Cache));
            });
        });
        b.dir("fontconfig", |b| b.rest(44, 3.1 * MB, Kind::Cache));
        b.dir("tracker3", |b| b.file("meta.db", 340.0 * MB, Kind::Cache));
    });
}

fn toolchains(b: &mut Builder) {
    b.dir(".cargo", |b| {
        b.dir("registry", |b| {
            b.dir("cache", |b| {
                b.dir("index.crates.io-6f17d22bba15001f", |b| {
                    for name in CRATE_FILES {
                        let size = b.rng.size(400.0 * KB, 80.0 * MB) as f64;
                        b.file(format!("{name}.crate"), size, Kind::Archive);
                    }
                    b.rest(1_844, 610.0 * MB, Kind::Archive);
                });
            });
            b.dir("src", |b| {
                b.dir("index.crates.io-6f17d22bba15001f", |b| {
                    b.many(36, 8.0 * MB, 240.0 * MB, Kind::Code, |r, _| {
                        let name = r.pick(CRATE_SOURCES);
                        format!("{name}-{}.{}.{}", r.below(4), r.below(90), r.below(20))
                    });
                    b.rest(1_806, 1.1 * GB, Kind::Code);
                });
            });
            b.dir("index", |b| b.rest(84_000, 260.0 * MB, Kind::Cache));
        });
        b.dir("bin", |b| {
            for tool in CARGO_TOOLS {
                let size = b.rng.size(4.0 * MB, 28.0 * MB) as f64;
                b.file(*tool, size, Kind::App);
            }
        });
    });
    b.dir(".rustup", |b| {
        b.dir("toolchains", |b| {
            for toolchain in TOOLCHAINS {
                b.dir(*toolchain, |b| {
                    b.dir("lib", |b| {
                        let llvm = b.rng.size(140.0 * MB, 190.0 * MB) as f64;
                        b.file("librustc_driver-a0f6b7a3c9d6e5b1.so", llvm, Kind::App);
                        b.file("libLLVM.so.19.1-rust-1.82.0-stable", 168.0 * MB, Kind::App);
                        b.dir("rustlib", |b| {
                            b.dir("x86_64-unknown-linux-gnu", |b| {
                                b.rest(212, 420.0 * MB, Kind::Build)
                            });
                            b.dir("wasm32-unknown-unknown", |b| {
                                b.rest(120, 160.0 * MB, Kind::Build)
                            });
                            b.dir("src", |b| b.rest(9_310, 210.0 * MB, Kind::Code));
                        });
                    });
                    b.dir("share", |b| {
                        b.dir("doc", |b| b.rest(40_120, 620.0 * MB, Kind::Document))
                    });
                });
            }
        });
        b.dir("downloads", |b| b.rest(2, 4.0 * KB, Kind::Other));
    });
    b.dir(".npm", |b| {
        b.dir("_cacache", |b| {
            b.dir("content-v2", |b| b.rest(31_008, 1.4 * GB, Kind::Cache));
            b.dir("index-v5", |b| b.rest(8_402, 92.0 * MB, Kind::Cache));
        });
    });
    b.dir(".vscode", |b| {
        b.dir("extensions", |b| {
            for name in EXTENSIONS {
                b.dir(*name, |b| {
                    let size = b.rng.size(3.0 * MB, 240.0 * MB) as f64;
                    b.some(30.0, 2400.0, size, Kind::App);
                });
            }
        });
    });
}

fn steam(b: &mut Builder) {
    b.dir("Steam", |b| {
        b.dir("steamapps", |b| {
            b.dir("common", |b| {
                for &(game, gigabytes, files) in GAMES {
                    b.dir(game, |b| {
                        let share = gigabytes * GB * 0.9 / files.len() as f64;
                        for file in files {
                            let size = b.rng.size(share * 0.4, share * 1.6) as f64;
                            b.file(*file, size, Kind::App);
                        }
                        let rest = gigabytes * GB * 0.1;
                        b.some(300.0, 9000.0, rest, Kind::App);
                    });
                }
            });
            b.dir("shadercache", |b| {
                for app in ["1086940", "1091500", "730", "1145350"] {
                    b.dir(app, |b| {
                        let size = b.rng.size(200.0 * MB, 2.4 * GB) as f64;
                        b.some(20.0, 400.0, size, Kind::Cache);
                    });
                }
            });
            b.dir("compatdata", |b| {
                for app in ["1086940", "1091500", "1145350"] {
                    b.dir(app, |b| {
                        b.dir("pfx", |b| b.rest(3_400, 680.0 * MB, Kind::App))
                    });
                }
            });
            b.dir("downloading", |b| {
                b.file("state_1145350_1145353.patch", 3.4 * GB, Kind::Cache)
            });
        });
        b.dir("ubuntu12_32", |b| b.rest(1_220, 980.0 * MB, Kind::App));
        b.dir("logs", |b| b.rest(64, 140.0 * MB, Kind::Other));
    });
}

fn flatpak(b: &mut Builder) {
    b.dir("flatpak", |b| {
        b.dir("app", |b| {
            for &(app, mb) in FLATPAKS {
                b.dir(app, |b| b.some(400.0, 6000.0, mb * MB, Kind::App));
            }
        });
        b.dir("runtime", |b| {
            for &(runtime, gb) in RUNTIMES {
                b.dir(runtime, |b| b.some(4000.0, 24000.0, gb * GB, Kind::App));
            }
        });
        b.dir("repo", |b| {
            b.dir("objects", |b| b.rest(61_024, 3.2 * GB, Kind::App))
        });
    });
}
