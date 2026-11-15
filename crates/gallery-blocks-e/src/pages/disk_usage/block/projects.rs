//! `~/Projects`: source trees and the build output, dependencies and data next to them.

use super::builder::{Builder, GB, KB, MB};
use super::kind::Kind;

#[rustfmt::skip]
const CRATES: &[&str] = &[
    "syn", "serde", "serde_derive", "tokio", "wgpu", "wgpu_core", "naga", "winit", "image",
    "regex", "regex_automata", "rayon", "hashbrown", "bevy_ecs", "bevy_render", "tracing", "clap",
    "anyhow", "thiserror", "proc_macro2", "quote", "parking_lot", "smallvec", "glam", "rustls",
    "hyper", "axum", "tower", "sqlx", "futures_util", "bytemuck", "ash", "gpu_alloc", "fontdue",
    "swash", "cosmic_text", "skrifa", "zerocopy", "ring", "aho_corasick",
];

#[rustfmt::skip]
const PACKAGES: &[&str] = &[
    "next", "@next/swc-linux-x64-gnu", "@swc/core-linux-x64-gnu", "typescript", "esbuild",
    "@esbuild/linux-x64", "react-dom", "react", "@img/sharp-libvips-linux-x64", "sharp",
    "prettier", "eslint", "@typescript-eslint/parser", "tailwindcss", "postcss", "lightningcss",
    "@playwright/test", "playwright-core", "date-fns", "lodash", "zod", "@radix-ui/react-dialog",
    "framer-motion", "three", "@tanstack/react-query", "webpack", "terser", "caniuse-lite",
    "@babel/core", "rxjs",
];

#[rustfmt::skip]
const PYTHON_PACKAGES: &[&str] = &[
    "numpy", "scipy", "pandas", "transformers", "triton", "pillow", "matplotlib", "jax",
    "opencv_python", "pyarrow",
];

pub fn projects(b: &mut Builder) {
    b.dir("Projects", |b| {
        rust_project(b, "tessera", 14.0, 46);
        rust_project(b, "lumen", 7.5, 34);
        rust_project(b, "vellum-cli", 2.2, 18);
        node_project(b, "atlas-web", 1.2);
        node_project(b, "pocket-dashboard", 0.7);
        python_project(b);
        android_project(b);
        b.dir("blog", |b| {
            b.dir("content", |b| {
                b.dir("posts", |b| {
                    b.many(26, 4.0 * KB, 40.0 * KB, Kind::Document, |r, i| {
                        let topic = r.pick(&["treemaps", "retained-ui", "gpu-text", "async-rust"]);
                        format!("2024-{:02}-{:02}-{topic}.md", 1 + i % 12, 1 + i)
                    });
                });
            });
            b.dir("static", |b| {
                b.many(18, 120.0 * KB, 6.0 * MB, Kind::Image, |r, _| {
                    format!("{}.{}", r.hex(8), r.pick(&["png", "jpg", "webp", "svg"]))
                });
            });
            b.dir("public", |b| b.rest(412, 96.0 * MB, Kind::Build));
            b.file("hugo.toml", 2.0 * KB, Kind::Code);
        });
        b.dir("dotfiles", |b| {
            for file in [
                "init.lua",
                "config.fish",
                ".gitconfig",
                "kitty.conf",
                "niri.kdl",
            ] {
                let size = b.rng.size(400.0, 24.0 * KB) as f64;
                b.file(file, size, Kind::Code);
            }
            b.dir(".git", |b| b.rest(310, 2.4 * MB, Kind::Other));
        });
    });
}

fn source(b: &mut Builder, files: usize) {
    b.dir("src", |b| {
        b.many(files, 2.0 * KB, 90.0 * KB, Kind::Code, |r, i| {
            let module = r.pick(&[
                "layout", "paint", "scene", "text", "input", "style", "atlas", "shader", "window",
                "event", "tree", "diff", "cache", "theme",
            ]);
            format!("{module}_{i}.rs")
        });
        b.file("lib.rs", 14.0 * KB, Kind::Code);
        b.file("main.rs", 3.0 * KB, Kind::Code);
    });
}

/// A Cargo workspace whose `target/` has grown to `target_gb`.
fn rust_project(b: &mut Builder, name: &str, target_gb: f64, crates: usize) {
    b.dir(name, |b| {
        source(b, crates / 2);
        b.dir("tests", |b| {
            for test in ["render", "layout", "parse", "snapshot", "input", "text"] {
                let size = b.rng.size(2.0 * KB, 40.0 * KB) as f64;
                b.file(format!("{test}.rs"), size, Kind::Code);
            }
        });
        b.dir("benches", |b| b.file("frame.rs", 8.0 * KB, Kind::Code));
        b.file("Cargo.toml", 3.0 * KB, Kind::Code);
        b.file("Cargo.lock", 140.0 * KB, Kind::Code);
        b.file("README.md", 9.0 * KB, Kind::Document);
        b.dir(".git", |b| {
            b.dir("objects", |b| {
                b.dir("pack", |b| {
                    let pack = b.rng.hex(40);
                    let size = b.rng.size(20.0 * MB, 180.0 * MB) as f64;
                    b.file(format!("pack-{pack}.pack"), size, Kind::Other);
                    b.file(format!("pack-{pack}.idx"), size / 30.0, Kind::Other);
                });
                b.some_sized((200.0, 3000.0), (4.0 * MB, 40.0 * MB), Kind::Other);
            });
        });
        b.dir("target", |b| {
            let gb = target_gb * GB;
            b.dir("debug", |b| {
                b.dir("deps", |b| {
                    for _ in 0..crates {
                        let crate_name = CRATES[b.rng.below(CRATES.len())];
                        let hash = b.rng.hex(16);
                        let size = b.rng.size(gb * 0.002, gb * 0.03) as f64;
                        b.file(format!("lib{crate_name}-{hash}.rlib"), size, Kind::Build);
                    }
                    let binary = format!("{}-{}", name.replace('-', "_"), b.rng.hex(16));
                    b.file(binary, gb * 0.04, Kind::Build);
                    b.some(1200.0, 4000.0, gb * 0.12, Kind::Build);
                });
                b.dir("incremental", |b| {
                    for _ in 0..crates / 4 {
                        let dir = format!("{}-{}", name.replace('-', "_"), b.rng.hex(13));
                        let size = b.rng.size(gb * 0.005, gb * 0.04) as f64;
                        b.dir(dir, |b| b.some(80.0, 900.0, size, Kind::Build));
                    }
                });
                b.dir("build", |b| b.some(400.0, 2000.0, gb * 0.05, Kind::Build));
                b.file(name.to_owned(), gb * 0.015, Kind::Build);
            });
            b.dir("release", |b| {
                b.dir("deps", |b| {
                    for _ in 0..crates / 2 {
                        let crate_name = CRATES[b.rng.below(CRATES.len())];
                        let hash = b.rng.hex(16);
                        let size = b.rng.size(gb * 0.002, gb * 0.02) as f64;
                        b.file(format!("lib{crate_name}-{hash}.rlib"), size, Kind::Build);
                    }
                    b.some(600.0, 2000.0, gb * 0.06, Kind::Build);
                });
                b.dir("build", |b| b.some(200.0, 900.0, gb * 0.02, Kind::Build));
            });
            b.dir("doc", |b| b.some(3000.0, 12000.0, gb * 0.03, Kind::Build));
        });
    });
}

/// A Next.js app: sources, `node_modules` and the `.next` build cache.
fn node_project(b: &mut Builder, name: &str, modules_gb: f64) {
    b.dir(name, |b| {
        b.dir("app", |b| {
            b.many(22, 1.0 * KB, 24.0 * KB, Kind::Code, |r, i| {
                let part = r.pick(&[
                    "page", "layout", "chart", "sidebar", "table", "filters", "auth", "api",
                ]);
                format!("{part}-{i}.tsx")
            });
        });
        b.dir("public", |b| {
            for image in [
                "hero.webp",
                "logo.svg",
                "og-image.png",
                "avatar.png",
                "pattern.svg",
            ] {
                let size = b.rng.size(20.0 * KB, 3.0 * MB) as f64;
                b.file(image, size, Kind::Image);
            }
        });
        b.file("package.json", 3.0 * KB, Kind::Code);
        b.file("pnpm-lock.yaml", 420.0 * KB, Kind::Code);
        b.file("tsconfig.json", 1.0 * KB, Kind::Code);
        b.dir("node_modules", |b| {
            let gb = modules_gb * GB;
            for package in PACKAGES.iter().take(18 + b.rng.below(12)) {
                let size = b.rng.size(gb * 0.003, gb * 0.09) as f64;
                let files = b.rng.size(12.0, 2400.0) as u32;
                b.dir(*package, |b| {
                    b.file("package.json", 4.0 * KB, Kind::Code);
                    b.rest(files, size, Kind::Code);
                });
            }
            b.dir(".pnpm", |b| b.some(20000.0, 60000.0, gb * 0.35, Kind::Code));
        });
        b.dir(".next", |b| {
            b.dir("cache", |b| {
                b.dir("webpack", |b| {
                    for build in [
                        "client-development",
                        "server-development",
                        "client-production",
                    ] {
                        b.many(3, 8.0 * MB, 120.0 * MB, Kind::Build, |_, i| {
                            format!("{build}-{i}.pack.gz")
                        });
                    }
                });
                b.dir("images", |b| b.rest(1420, 220.0 * MB, Kind::Build));
            });
            b.dir("server", |b| b.rest(640, 84.0 * MB, Kind::Build));
            b.dir("static", |b| b.rest(310, 46.0 * MB, Kind::Build));
        });
    });
}

/// A machine-learning experiment: a virtual environment, data sets and checkpoints.
fn python_project(b: &mut Builder) {
    b.dir("pixel-forge", |b| {
        b.dir("src", |b| {
            for module in [
                "train", "model", "dataset", "augment", "eval", "losses", "export",
            ] {
                let size = b.rng.size(2.0 * KB, 40.0 * KB) as f64;
                b.file(format!("{module}.py"), size, Kind::Code);
            }
        });
        b.dir(".venv", |b| {
            b.dir("lib", |b| {
                b.dir("python3.12", |b| {
                    b.dir("site-packages", |b| {
                        b.dir("torch", |b| {
                            b.dir("lib", |b| {
                                b.file("libtorch_cuda.so", 1.48 * GB, Kind::App);
                                b.file("libtorch_cpu.so", 520.0 * MB, Kind::App);
                                b.file("libcudnn_engines_precompiled.so.9", 590.0 * MB, Kind::App);
                                b.file("libnccl.so.2", 240.0 * MB, Kind::App);
                            });
                            b.rest(13_280, 690.0 * MB, Kind::Code);
                        });
                        b.dir("nvidia", |b| {
                            for lib in [
                                "cublas",
                                "cudnn",
                                "cusparse",
                                "cufft",
                                "nccl",
                                "cuda_runtime",
                            ] {
                                let size = b.rng.size(80.0 * MB, 900.0 * MB) as f64;
                                b.dir(lib, |b| b.some(10.0, 200.0, size, Kind::App));
                            }
                        });
                        for package in PYTHON_PACKAGES {
                            let size = b.rng.size(20.0 * MB, 640.0 * MB) as f64;
                            b.dir(*package, |b| b.some(80.0, 4000.0, size, Kind::Code));
                        }
                    });
                });
            });
        });
        b.dir("data", |b| {
            b.many(12, 120.0 * MB, 2.4 * GB, Kind::Archive, |r, i| {
                let set = r.pick(&["train", "val", "laion-subset", "faces"]);
                format!("{set}-{i:03}.{}", r.pick(&["parquet", "npz", "tar"]))
            });
        });
        b.dir("checkpoints", |b| {
            b.many(7, 1.1 * GB, 2.8 * GB, Kind::Build, |_, i| {
                format!("step-{:06}.safetensors", (i + 1) * 20_000)
            });
        });
        b.dir("wandb", |b| b.rest(2_904, 610.0 * MB, Kind::Other));
        b.file("pyproject.toml", 2.0 * KB, Kind::Code);
    });
}

fn android_project(b: &mut Builder) {
    b.dir("orbit-android", |b| {
        b.dir("app", |b| {
            b.dir("src", |b| {
                b.many(24, 2.0 * KB, 30.0 * KB, Kind::Code, |r, i| {
                    let class =
                        r.pick(&["Main", "Orbit", "Settings", "Sync", "Widget", "ViewModel"]);
                    format!("{class}{i}.kt")
                });
                b.rest(180, 12.0 * MB, Kind::Image);
            });
            b.dir("build", |b| {
                b.dir("intermediates", |b| b.rest(14_210, 1.6 * GB, Kind::Build));
                b.dir("outputs", |b| {
                    b.file("app-debug.apk", 84.0 * MB, Kind::Build);
                    b.file("app-release.aab", 41.0 * MB, Kind::Build);
                });
                b.dir("tmp", |b| b.rest(820, 260.0 * MB, Kind::Build));
            });
        });
        b.dir(".gradle", |b| {
            b.dir("8.10.2", |b| b.rest(1_402, 420.0 * MB, Kind::Cache));
            b.dir("buildOutputCleanup", |b| b.rest(3, 40.0 * KB, Kind::Cache));
        });
        b.file("build.gradle.kts", 4.0 * KB, Kind::Code);
        b.file("settings.gradle.kts", 1.0 * KB, Kind::Code);
    });
}
