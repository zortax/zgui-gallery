//! The Installation page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use crate::parts::RefTableProps;
use examples::counter::FirstCounterProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Installation",
            lead = "Add zgui and zgui-ui to a Cargo project and open a first window.",
            trail = vec!["Getting started"],
            crates = vec!["zgui", "zgui-ui", "zgui-ui-tokens", "zgui-ui-icons"]
        ) {
            Example(files = sources!["examples/counter.rs", "examples/counter.css"]) {
                FirstCounter()
            }
            Section(
                title = "Requirements",
                description = "Rust 1.90 or later. On Linux, a few system libraries."
            ) {
                Prose(text = "zgui renders with Vulkan or OpenGL on Linux, Metal on macOS and \
                              Direct3D 12 on Windows. macOS and Windows need only the Rust \
                              toolchain. On Linux, install the Wayland, X11, xkbcommon and \
                              fontconfig development packages:")
                CodeBlock(code = SYSTEM_LIBS, lang = Lang::Bash, title = "Linux")
                Prose(text = "Without a GPU, Mesa's software rasteriser works. The headless test \
                              backend needs no GPU or display server.")
            }
            Section(title = "Add the crates") {
                CodeBlock(code = CARGO_NEW, lang = Lang::Bash)
                CodeBlock(code = CARGO_TOML, lang = Lang::Toml, title = "Cargo.toml")
                RefTable(
                    columns = "minmax(170px, auto) 1fr",
                    head = &["Crate", "Contents"],
                    rows = CRATES,
                    label = "Crates"
                )
                Callout(kind = CalloutKind::Tip, title = "Faster font lookup") {
                    Prose(text = "The zgui repository has an optional `fontique` patch that \
                                  caches resolved font families between paragraphs:")
                    CodeBlock(code = FONTIQUE_PATCH, lang = Lang::Toml)
                }
            }
            Section(title = "Imports") {
                CodeBlock(code = IMPORTS, lang = Lang::Rust)
                Prose(text = "`view!` looks up a component through the `FooProps` type that \
                              `#[component]` generates. The preludes export both. For your own \
                              components, import the props type: \
                              `use crate::counter::CounterProps;`.")
                Prose(text = "Signal methods such as `get`, `set` and `update` are trait \
                              methods, so they need `zgui::prelude::*` in scope.")
            }
            Section(title = "Open a window") {
                CodeBlock(
                    code = MAIN_RS,
                    lang = Lang::Rust,
                    title = "src/main.rs",
                    max_lines = 48_usize
                )
                RefTable(
                    columns = "minmax(170px, auto) 1fr",
                    head = &["Method", "Description"],
                    rows = BUILDER,
                    label = "Application builder methods"
                )
                Prose(text = "`ThemeProvider` installs the `--zui-*` tokens that zgui-ui \
                              components read. Without it (or your own token declarations), \
                              components render unstyled. The outermost provider declares on \
                              `:root`, so portalled menus and dialogs are themed too.")
                Prose(text = "CSS `@font-face` does not load fonts. Register font bytes on a \
                              `Fonts` collection before the window opens. The default sans token \
                              is **Geist**. `Fonts::system()` falls back to installed fonts; \
                              `Fonts::shipped_only()` uses only the fonts you register.")
            }
            Section(
                title = "The first component",
                description = "The counter at the top of this page."
            ) {
                Prose(text = "A `#[component]` function runs **once**, when the view is built. \
                              Later changes go through signals: `RwSignal::new(0)` creates one \
                              and `count.update(|n| *n += 1)` writes it.")
                Prose(text = "`text {{move || count.get().to_string()}}` is a reactive hole. The \
                              closure re-runs whenever a signal it reads changes. Without \
                              `move ||`, the text is set once.")
                Prose(text = "`on:click` attaches a listener. `Button` is focusable and responds \
                              to Enter and Space, so the same listener handles pointer and \
                              keyboard.")
                Prose(text = "The styles live in a sibling CSS file, loaded with `include_str!` \
                              and installed by the component. They use only tokens, so the \
                              counter follows the theme.")
                row(class = "doc-row") {
                    PageLink(to = "reactivity") {"Reactivity & state"}
                    PageLink(to = "styling") {"Styling & variants"}
                    PageLink(to = "theming") {"Theming"}
                }
            }
            Section(
                title = "Ecosystem crates from git",
                description = "zgui-editor, zgui-flow and zgui-terminal are not on crates.io yet."
            ) {
                Prose(text = "These crates depend on zgui through its git repository. Mixed with \
                              the crates.io release, Cargo would build two incompatible copies \
                              of zgui. Patch the git source to point at crates.io:")
                CodeBlock(code = ECOSYSTEM_TOML, lang = Lang::Toml, title = "Cargo.toml")
                Callout(kind = CalloutKind::Note) {
                    Prose(text = "Put the patch in the workspace root manifest, or the binary's \
                                  if there is no workspace. `cargo tree -d | rg zgui` should \
                                  print nothing.")
                }
            }
            Section(title = "Run and debug") {
                CodeBlock(code = ENV_VARS, lang = Lang::Bash)
                Prose(text = "CSS declarations the style engine can't use are dropped and logged \
                              under the `zgui::css` tracing target, in release builds too. Check \
                              there when a rule has no effect.")
                Prose(text = "If the reactive engine's effects feature is resolved away, the \
                              first frame renders but nothing updates. \
                              `assert!(zgui::reactive::effects_are_enabled())` at the start of \
                              `main` catches this.")
            }
        }
    }
}

const CRATES: &[&[&str]] = &[
    &[
        "zgui",
        "The framework: reactivity, `view!`, CSS, layout, text, rendering and platform \
        integration.",
    ],
    &[
        "zgui-ui",
        "The component library: buttons, forms, menus, dialogs, tables and more.",
    ],
    &[
        "zgui-ui-tokens",
        "Design tokens, presets and `ThemeProvider`. Required by zgui-ui; also usable on its \
        own.",
    ],
    &[
        "zgui-ui-icons",
        "The `Icon` component and 23 icon constants.",
    ],
    &[
        "zgui-ui-primitives",
        "Headless building blocks: `Presence`, `FocusScope`, `RovingFocus`, `Popper`, \
        `DismissableLayer` and `Binding`.",
    ],
];

const BUILDER: &[&[&str]] = &[
    &["with_title", "The window title."],
    &["with_size", "The initial size, in CSS pixels."],
    &["with_min_size", "The minimum size."],
    &[
        "with_fonts",
        "The `Fonts` collection used for text. Defaults to `Fonts::system()`.",
    ],
    &[
        "with_stylesheet",
        "Adds an application stylesheet to every window. Later sheets win ties.",
    ],
    &[
        "with_theme",
        "Requests a light or dark window frame from the platform. Does not affect tokens.",
    ],
    &[
        "with_context",
        "Runs before the first window opens. Provide shared state here.",
    ],
    &[
        "with_decorations",
        "The window frame. Defaults to `Decorations::Full`.",
    ],
    &[
        "with_application_id",
        "The identifier desktops use for icons and window rules.",
    ],
    &[
        "run",
        "Opens the main window and runs the event loop. The closure builds the root view.",
    ],
];

const SYSTEM_LIBS: &str = r#"# Debian and Ubuntu
sudo apt-get install -y --no-install-recommends \
  pkg-config libx11-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev libxcb1-dev libxcursor-dev libxi-dev libxrandr-dev \
  libfontconfig1-dev

# Arch
sudo pacman -S --needed pkgconf libx11 libxkbcommon libxkbcommon-x11 \
  wayland libxcb libxcursor libxi libxrandr fontconfig

# Fedora
sudo dnf install pkgconf-pkg-config libX11-devel libxkbcommon-devel \
  libxkbcommon-x11-devel wayland-devel libxcb-devel libXcursor-devel \
  libXi-devel libXrandr-devel fontconfig-devel"#;

const CARGO_NEW: &str = r#"cargo new my-app
cd my-app
cargo add zgui zgui-ui zgui-ui-tokens zgui-ui-icons"#;

const CARGO_TOML: &str = r#"[package]
name = "my-app"
version = "0.1.0"
edition = "2024"

[dependencies]
zgui = "0.1"
zgui-ui = "0.1"
zgui-ui-tokens = "0.1"
zgui-ui-icons = "0.1"

# Optional: background work on a tokio runtime, so tasks can await tokio timers and sockets.
# zgui = { version = "0.1", features = ["tokio"] }

# Release-like speed for the framework in debug builds of your own code.
[profile.dev.package."*"]
opt-level = 3"#;

const FONTIQUE_PATCH: &str = r#"[patch.crates-io]
fontique = { git = "https://github.com/zortax/zgui", tag = "v0.1.0" }"#;

const IMPORTS: &str = r#"// Signals, view!, #[component], css!, events and app().
use zgui::prelude::*;
// Every component together with the FooProps type view! resolves it through.
use zgui_ui::prelude::*;
// ThemeProvider, ColorScheme, Theme and Preset.
use zgui_ui_tokens::prelude::*;
// Icon and IconSize. The icons themselves are constants in zgui_ui_icons::set.
use zgui_ui_icons::prelude::*;"#;

const MAIN_RS: &str = r#"use std::sync::Arc;

use zgui::prelude::*;
use zgui_ui_tokens::prelude::*;

mod counter;
use counter::CounterProps;

/// The application sheet: the window surface reads the theme's tokens.
const SHEET: &str = css!(
    ":root {
        background-color: var(--zui-color-background);
        color: var(--zui-color-foreground);
        font-family: var(--zui-type-family-sans);
    }
    .app { height: 100%; align-items: center; justify-content: center; }"
);

fn main() -> Result<(), zgui::Error> {
    // Faces are registered from bytes before the window opens. The default sans token names
    // Geist, so every component picks this family up.
    let fonts = Fonts::system();
    for face in [
        &include_bytes!("../fonts/Geist-400.ttf")[..],
        &include_bytes!("../fonts/Geist-600.ttf")[..],
    ] {
        fonts.register(Arc::new(face), Some("Geist")).expect("a bundled face parses");
    }

    app()
        .with_title("My app")
        .with_size(960.0, 640.0)
        .with_min_size(480.0, 360.0)
        .with_fonts(fonts)
        .with_stylesheet(SHEET)
        .run(|| {
            view! {
                ThemeProvider(scheme = ColorScheme::System) {
                    column(class = "app") {
                        Counter()
                    }
                }
            }
        })
}"#;

const ECOSYSTEM_TOML: &str = r#"[dependencies]
zgui = "0.1"
zgui-ui = "0.1"
zgui-editor = { git = "https://github.com/zortax/zgui-editor", features = ["all-languages"] }
zgui-flow = { git = "https://github.com/zortax/zgui-flow" }
zgui-terminal = { git = "https://github.com/zortax/zgui-terminal", features = ["pty"] }

# The ecosystem crates name zgui through its git repository. Redirect those names to the
# crates.io release so that the whole graph shares one copy of every zgui type.
[patch."https://github.com/zortax/zgui"]
zgui = { version = "0.1" }
zgui-interned = { version = "0.1" }
zgui-css = { version = "0.1" }
zgui-text-style = { version = "0.1" }
zgui-ui = { version = "0.1" }
zgui-ui-tokens = { version = "0.1" }
zgui-ui-icons = { version = "0.1" }"#;

const ENV_VARS: &str = r#"# Linux: force the portable winit backend instead of native Wayland.
ZGUI_PLATFORM=winit cargo run --release

# Restrict the graphics APIs that are tried: vulkan, metal, dx12, gl, all, none.
ZGUI_BACKENDS=gl cargo run --release

# With a tracing subscriber installed (tracing-subscriber's EnvFilter), print every
# declaration the style engine dropped.
RUST_LOG=zgui::css=warn cargo run"#;
