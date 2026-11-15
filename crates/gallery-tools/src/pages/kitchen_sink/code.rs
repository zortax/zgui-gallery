//! The code strip: a highlighted snippet beside the theme's sixteen terminal colours.

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

/// What the snippet shows: enough Rust to light up every common capture.
const SNIPPET: &str = r#"/// A theme is three files and a line in the registry.
#[derive(Clone, Debug)]
pub struct Theme<'a> {
    pub name: &'a str,
    pub radius: f32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let themes = vec![Theme { name: "aurora", radius: 20.0 }];
    for (index, theme) in themes.iter().enumerate() {
        println!("{index}: {} at {:.1}px", theme.name, theme.radius);
    }
    Ok(())
}"#;

/// The eight colour names, in terminal order.
const NAMES: [&str; 8] = [
    "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
];

/// A snippet and a terminal palette, side by side.
#[component]
pub(crate) fn CodeTile() -> impl IntoView {
    view! {
        box(class = "sink__code") {
            CodeBlock(code = SNIPPET, lang = Lang::Rust, title = "src/theme.rs", line_numbers = true)
            column(class = "sink__terminal") {
                row(class = "sink__terminal-line") {
                    text(class = "sink__term-prompt") {"~/gallery"}
                    text(class = "sink__term-arrow") {"\u{a0}❯\u{a0}"}
                    text {"cargo run --release"}
                }
                row(class = "sink__terminal-line") {
                    text(class = "sink__term-ok") {"\u{a0}\u{a0}\u{a0}Compiling"}
                    text {"\u{a0}gallery-tools v0.1.0"}
                }
                row(class = "sink__terminal-line") {
                    text(class = "sink__term-warn") {"warning"}
                    text {":\u{a0}unused variable\u{a0}"}
                    text(class = "sink__term-info") {"`theme`"}
                }
                row(class = "sink__terminal-line") {
                    text(class = "sink__term-ok") {"\u{a0}\u{a0}\u{a0}\u{a0}Finished"}
                    text {"\u{a0}release in 4.2s"}
                }
                row(class = "sink__terminal-line") {
                    text(class = "sink__term-prompt") {"~/gallery"}
                    text(class = "sink__term-arrow") {"\u{a0}❯\u{a0}"}
                    text {"ls"}
                }
                row(class = "sink__terminal-line") {
                    text(class = "sink__term-dir") {"assets"}
                    text {"\u{a0}\u{a0}"}
                    text(class = "sink__term-dir") {"crates"}
                    text {"\u{a0}\u{a0}"}
                    text(class = "sink__term-dir") {"src"}
                    text {"\u{a0}\u{a0}Cargo.toml\u{a0}\u{a0}"}
                    text(class = "sink__term-exec") {"run.sh"}
                }
                row(class = "sink__terminal-line") {
                    text(class = "sink__term-prompt") {"~/gallery"}
                    text(class = "sink__term-arrow") {"\u{a0}❯\u{a0}"}
                    text {"git status -sb"}
                }
                row(class = "sink__terminal-line") {
                    text(class = "sink__term-ok") {"## main"}
                    text {"...origin/main "}
                    text(class = "sink__term-err") {"[ahead 2]"}
                }
                row(class = "sink__terminal-line") {
                    text(class = "sink__term-err") {"\u{a0}M"}
                    text {"\u{a0}assets/themes/aurora/extras.css"}
                }
                row(class = "sink__terminal-line") {
                    text(class = "sink__term-err") {"??"}
                    text {"\u{a0}assets/themes/phosphor/"}
                }
                column(class = "sink__swatches") {
                    row(class = "sink__swatch-row") {
                        {NAMES.iter().map(|name| {
                            let colour = format!("var(--terminal-{name})");
                            view! { box(class = "sink__swatch", style:background-color = Some(colour)) {} }.into_view()
                        }).collect::<Vec<_>>()}
                    }
                    row(class = "sink__swatch-row") {
                        {NAMES.iter().map(|name| {
                            let colour = format!("var(--terminal-bright-{name})");
                            view! { box(class = "sink__swatch", style:background-color = Some(colour)) {} }.into_view()
                        }).collect::<Vec<_>>()}
                    }
                }
            }
        }
    }
}
