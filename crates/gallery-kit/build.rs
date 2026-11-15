//! Generates the Lucide icon table from the vendored files in `assets/icons/lucide`.
//!
//! Each icon becomes one `&str` constant that holds the SVG document. `ALL` lists every icon with
//! its tags and categories for the icon browser and the command palette.

use std::fmt::Write as _;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let dir = manifest.join("../../assets/icons/lucide");
    let dir = dir
        .canonicalize()
        .expect("the vendored Lucide directory exists");
    println!("cargo:rerun-if-changed={}", dir.display());

    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("the Lucide directory is readable")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == "svg").then(|| path.file_stem()?.to_str().map(str::to_owned))?
        })
        .collect();
    names.sort();

    let mut consts = String::new();
    let mut table = String::from(
        "/// Every vendored icon, in name order.\npub static ALL: &[LucideEntry] = &[\n",
    );
    for name in &names {
        let ident = const_name(name);
        let svg = dir.join(format!("{name}.svg"));
        writeln!(consts, "/// The `{name}` icon.").unwrap();
        writeln!(
            consts,
            "pub const {ident}: &str = include_str!({:?});",
            svg.display().to_string()
        )
        .unwrap();

        let meta: serde_json::Value = std::fs::read_to_string(dir.join(format!("{name}.json")))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or(serde_json::Value::Null);
        let strings = |key: &str| -> Vec<String> {
            meta.get(key)
                .and_then(serde_json::Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| {
                            item.as_str()
                                .map(str::to_owned)
                                .or_else(|| item.get("name")?.as_str().map(str::to_owned))
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        let mut tags = strings("tags");
        tags.extend(strings("aliases"));
        let categories = strings("categories");
        let deprecated = meta
            .get("deprecated")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
        writeln!(
            table,
            "    LucideEntry {{ name: {name:?}, const_name: {ident:?}, svg: {ident}, tags: &{tags:?}, categories: &{categories:?}, deprecated: {deprecated} }},"
        )
        .unwrap();
    }
    table.push_str("];\n");

    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("lucide.rs");
    std::fs::write(out, consts + &table).expect("the generated table is writable");
}

/// `arrow-up-right` becomes `ARROW_UP_RIGHT`; a leading digit gets an `I_` prefix.
fn const_name(name: &str) -> String {
    let upper = name.replace('-', "_").to_ascii_uppercase();
    if upper.starts_with(|c: char| c.is_ascii_digit()) {
        format!("I_{upper}")
    } else {
        upper
    }
}
