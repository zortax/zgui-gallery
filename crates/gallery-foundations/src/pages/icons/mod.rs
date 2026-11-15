//! The Icons page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use crate::parts::RefTableProps;
use examples::colors::IconColorsProps;
use examples::icon_set::IconSetProps;
use examples::lucide::LucideIconsProps;
use examples::reactive::ReactiveIconsProps;
use examples::sizes::IconSizesProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Icons",
            lead = "The zgui-ui icon set, and any SVG document (such as Lucide) on a vector \
                    element. Both are sized and coloured with CSS.",
            trail = vec!["Foundations"],
            crates = vec!["zgui-ui-icons", "zgui::elements::vector", "gallery-kit::icons"]
        ) {
            Section(
                title = "The zgui-ui icon set",
                description = "23 icons in five modules, each a `const IconData`."
            ) {
                Prose(text = "`Icon(icon = CHECK)` renders a `vector` element with the classes \
                              `zui-icon` and `zui-icon--<size>` and a `data-icon` attribute. \
                              Icons are not in the prelude; import them from \
                              `zgui_ui_icons::set::<module>`. Unused icons are not linked.")
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Example(
                    title = "All icons",
                    description = "All 23 at the Xl size.",
                    files = sources!["examples/icon_set.rs", "examples/icon_set.css"]
                ) {
                    IconSet()
                }
                RefTable(
                    columns = "minmax(120px, auto) minmax(230px, auto) 1fr",
                    head = &["Prop", "Type", "Notes"],
                    rows = ICON_PROPS,
                    code = 2_usize,
                    label = "Icon props"
                )
            }
            Section(title = "Sizes") {
                Prose(text = "`size` maps to `--zui-icon-sm`, `-md`, `-lg` or `-xl` (12, 16, 20 \
                              and 24px by default). For other sizes, set `--zui-icon-size` on \
                              the icon, or a step such as `--zui-icon-md` on a container. Icons \
                              are `flex: none`.")
                Example(
                    title = "Steps and overrides",
                    description = "A zgui-ui icon and a Lucide icon at each step, plus two \
                                   custom sizes.",
                    files = sources!["examples/sizes.rs", "examples/sizes.css"]
                ) {
                    IconSizes()
                }
            }
            Section(title = "Colour") {
                Prose(text = "Icons use the element's `color`, like text, and `currentColor` in \
                              an SVG document resolves to the same value. Set `color` on the \
                              icon or a container, or `--zgui-fill` / `--zgui-stroke` to differ \
                              from the surrounding text.")
                Example(
                    title = "Colour from CSS",
                    description = "Status colours, icons inheriting their button's colour, a \
                                   hover tint and a fill override.",
                    files = sources!["examples/colors.rs", "examples/colors.css"]
                ) {
                    IconColors()
                }
                Callout(kind = CalloutKind::Warning) {
                    Prose(text = "The CSS properties `fill` and `stroke` are not supported. Use \
                                  `color`, `--zgui-fill`, `--zgui-stroke` and \
                                  `--zgui-stroke-width`.")
                }
            }
            Section(title = "Reactive and custom icons") {
                Prose(text = "`icon` accepts a signal, so one element can switch outlines. \
                              Custom icons are `const IconData` values: a name, the size of \
                              their square viewbox and an SVG path. Holes are subpaths wound in \
                              the opposite direction.")
                Example(
                    title = "A chevron, a custom icon and a spinner",
                    description = "The frame is a custom `IconData`; the spinner uses a keyframe \
                                   animation.",
                    files = sources!["examples/reactive.rs", "examples/reactive.css"]
                ) {
                    ReactiveIcons()
                }
            }
            Section(title = "Lucide and other SVG documents") {
                Prose(text = "`vector(prop:svg = SOURCE)` draws an SVG document: paths, shapes, \
                              strokes, gradients, transforms, `use` and clip paths. Text, \
                              images, filters and masks are ignored. Vectors have no intrinsic \
                              size, so set a width and height. Elements with the same source \
                              share one parsed drawing.")
                Prose(text = "The gallery wraps Lucide icons in a `Lucide` component that reuses \
                              the `zui-icon` size classes. Its stylesheet sets \
                              `--zgui-fill: none` and `--zgui-stroke: currentColor`, since Lucide \
                              icons are stroked.")
                Example(
                    title = "Raw, wrapped and restroked",
                    description = "A raw vector, five wrapped icons, and five with a stroke \
                                   width set by the slider.",
                    files = sources!["examples/lucide.rs", "examples/lucide.css"]
                ) {
                    LucideIcons()
                }
                CodeBlock(code = LUCIDE_COMPONENT, lang = Lang::Rust, title = "icons/view.rs")
                CodeBlock(code = LUCIDE_CSS, lang = Lang::Css, title = "icons/lucide.css")
            }
            Section(
                title = "Vendoring Lucide",
                description = "A build script that turns a folder of SVG files into constants."
            ) {
                Prose(text = "Copy the SVG and JSON files from the Lucide repository (ISC \
                              licence) into your project. A build script generates one `&str` \
                              constant per icon with `include_str!`, plus a table of tags for \
                              search. Unused icons are dropped by the linker. The gallery's \
                              `crates/gallery-kit/build.rs` works this way.")
                CodeBlock(
                    code = BUILD_RS,
                    lang = Lang::Rust,
                    title = "build.rs",
                    max_lines = 40_usize
                )
                CodeBlock(code = LIB_RS, lang = Lang::Rust, title = "src/icons.rs")
                CodeBlock(code = BUILD_TOML, lang = Lang::Toml, title = "Cargo.toml")
                row(class = "doc-row") {
                    PageLink(to = "tools/icons") {"Browse all 1,666 icons"}
                    PageLink(to = "icon") {"Icon component"}
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui_ui_icons::prelude::*; // Icon, IconData, IconSize
use zgui_ui_icons::set::{chevron::CHEVRON_RIGHT, mark::CHECK};

view! {
    row(class = "setting") {
        Icon(icon = CHECK, size = IconSize::Sm)    // hidden from assistive technology
        text {"Two-factor authentication"}
        spacer()
        Icon(icon = CHEVRON_RIGHT, label = "Open") // an image named "Open"
    }
}"#;

const ICON_PROPS: &[&[&str]] = &[
    &[
        "icon",
        "Signal<IconData, LocalStorage>",
        "A constant or a signal. Required.",
    ],
    &[
        "size",
        "IconSize",
        "Sm, Md, Lg or Xl. Defaults to Md. Not reactive.",
    ],
    &[
        "label",
        "Option<String>",
        "The accessible name. Without it, the icon is hidden from assistive \
        technology.",
    ],
    &["class", "Classes", "Merged after the icon's own classes."],
    &[
        "attrs",
        "Attrs",
        "Forwarded attributes, applied after the icon's own.",
    ],
];

const LUCIDE_COMPONENT: &str = r#"use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui_icons::{IconSize, IconStyle, IconVariants};

#[component]
pub fn Lucide(
    /// One of the generated `lucide::*` constants: an SVG document.
    #[prop(into)]
    icon: Signal<&'static str, LocalStorage>,
    #[prop(default = IconSize::Md)]
    size: IconSize,
    #[prop(into, optional)]
    label: Option<String>,
    #[prop(into, optional)]
    class: Classes,
    #[prop(attrs)]
    attrs: Attrs,
) -> impl IntoView {
    // The zgui-ui icon sheet sizes it; the Lucide sheet strokes it.
    install_stylesheet("zui-icon", IconStyle::CSS);
    install_stylesheet("lucide", include_str!("lucide.css"));
    let variants = IconVariants { size };
    let semantics = Attrs::new().a11y_from(match label {
        Some(text) => A11yBinding::new(Role::Image).label(text),
        None => A11yBinding::new(Role::Image).hidden(true),
    });

    view! {
        vector(
            class = variants.classes(),
            class = IconStyle::CLASS,
            class = "lucide",
            attr:data-size = variants.data_attributes()[0].1,
            prop:svg = move || PropValue::from(icon.get()),
            {..semantics},
            {..attrs},
            class = class
        )
    }
}"#;

const LUCIDE_CSS: &str = r#"/* Lucide is stroked, not filled. Widths are in 24-unit space. */
.lucide {
    --zgui-fill: none;
    --zgui-stroke: currentColor;
    --zgui-stroke-width: var(--icon-stroke, 2px);
}"#;

const BUILD_RS: &str = r#"//! One constant per vendored Lucide icon, and a table for search.

use std::fmt::Write as _;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("icons/lucide");
    println!("cargo:rerun-if-changed={}", dir.display());

    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("the icon folder exists")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == "svg").then(|| path.file_stem()?.to_str().map(str::to_owned))?
        })
        .collect();
    names.sort();

    let mut out = String::from("pub static ALL: &[(&str, &str, &[&str])] = &[\n");
    let mut consts = String::new();
    for name in &names {
        // `arrow-up-right` becomes `ARROW_UP_RIGHT`; a leading digit gets a prefix.
        let mut ident = name.replace('-', "_").to_ascii_uppercase();
        if ident.starts_with(|c: char| c.is_ascii_digit()) {
            ident.insert_str(0, "I_");
        }
        let svg = dir.join(format!("{name}.svg"));
        let path = svg.display().to_string();
        writeln!(consts, "pub const {ident}: &str = include_str!({path:?});").unwrap();

        // Lucide's JSON lists search tags; serde_json is a build-dependency only.
        let tags: Vec<String> = std::fs::read_to_string(dir.join(format!("{name}.json")))
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .and_then(|meta| meta.get("tags")?.as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|tag| tag.as_str().map(str::to_owned))
            .collect();
        writeln!(out, "    ({name:?}, {ident}, &{tags:?}),").unwrap();
    }
    out.push_str("];\n");

    let target = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("lucide.rs");
    std::fs::write(target, consts + &out).unwrap();
}"#;

const LIB_RS: &str = r#"/// The vendored Lucide icons: a constant per SVG file, `ALL` for search.
pub mod lucide {
    include!(concat!(env!("OUT_DIR"), "/lucide.rs"));
}

// Anywhere in a view:
view! { Lucide(icon = lucide::ROCKET, size = IconSize::Lg) }"#;

const BUILD_TOML: &str = r#"[package]
build = "build.rs"

[build-dependencies]
serde_json = "1""#;
