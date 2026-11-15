//! The Theming page.

mod examples;

use gallery_kit::prelude::*;
use gallery_kit::theme::{GalleryTheme, Swatch, THEMES, swatch, use_theme_state};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_tokens::ColorScheme;

use crate::parts::RefTableProps;
use examples::presets::PresetPlaygroundProps;
use examples::subtree::SubtreeTokensProps;
use examples::with_css::ThemeFromCssProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    install_stylesheet("gallery-foundations-theming", include_str!("theming.css"));

    view! {
        DocPage(
            title = "Theming",
            lead = "A theme is a set of design tokens: CSS custom properties read by every \
                    zgui-ui component. Install them with ThemeProvider and switch them at run \
                    time.",
            trail = vec!["Foundations"],
            crates = vec!["zgui-ui-tokens"]
        ) {
            Section(
                title = "ThemeProvider",
                description = "Tokens for a window, in light and dark."
            ) {
                Prose(text = "Wrap the interface in a `ThemeProvider`. It installs the tokens \
                              and renders a `display: contents` element. `light` and `dark` hold \
                              the two themes, and `scheme` picks one: `ColorScheme::Light`, \
                              `Dark`, or `System` to follow `prefers-color-scheme`. Without a \
                              provider, zgui-ui components render unstyled.")
                CodeBlock(code = PROVIDER, lang = Lang::Rust)
                RefTable(
                    columns = "minmax(120px, auto) minmax(220px, auto) 1fr",
                    head = &["Prop", "Type", "Default"],
                    rows = PROVIDER_PROPS,
                    code = 2_usize,
                    label = "ThemeProvider props"
                )
                Callout(kind = CalloutKind::Note, title = "Where the tokens land") {
                    Prose(text = "The outermost provider declares tokens on `:root`, so \
                                  portalled menus, dialogs and toasts are themed too. A nested \
                                  provider only themes its subtree; surfaces portalled from \
                                  inside it use the root tokens.")
                }
            }
            Section(
                title = "Presets and schemes",
                description = "Built-in themes, switchable at run time."
            ) {
                Prose(text = "zgui-ui-tokens ships five presets: `Base`, `Ocean`, `Ember`, \
                              `Terminal` and `Midnight`, each with `light()` and `dark()`. Pass \
                              signals to the provider to switch themes without remounting. \
                              `use_theme()` returns the nearest provider's context, for values \
                              needed in Rust such as chart colours.")
                Example(
                    title = "A nested provider",
                    description = "This preview has its own provider inside the gallery's. \
                                   Changing it doesn't affect the rest of the page.",
                    files = sources!["examples/presets.rs", "examples/presets.css"]
                ) {
                    PresetPlayground()
                }
            }
            Section(
                title = "Themes written in CSS",
                description = "Theme::with_css applies declarations on top of a base theme."
            ) {
                Prose(text = "`Theme::dark().with_css(\"--zui-color-primary: …;\")` starts from \
                              the default dark tokens and applies your declarations. Unknown \
                              names are ignored and a wrapping `:root { … }` is accepted. \
                              `apply_css` does the same in place and returns the number of \
                              matched tokens.")
                Example(
                    title = "Live theme editing",
                    description = "The preview's dark theme is built from the text area.",
                    files = sources!["examples/with_css.rs", "examples/with_css.css"]
                ) {
                    ThemeFromCss()
                }
                Callout(kind = CalloutKind::Tip, title = "Base sizes") {
                    Prose(text = "Spacing and radii derive from `--zui-space-base` and \
                                  `--zui-radius-base`. Type sizes are absolute, so changing text \
                                  size doesn't change spacing.")
                }
            }
            Section(
                title = "Overriding tokens for a subtree",
                description = "Set tokens on a container with var:."
            ) {
                Prose(text = "Custom properties inherit, so `var:--zui-color-primary = …` on a \
                              container changes every component inside it. Derived tokens such \
                              as `--zui-radius-md` are computed on `:root`, so override them \
                              directly; changing `--zui-radius-base` on a container won't affect \
                              them.")
                Example(
                    title = "Subtree override",
                    description = "The right panel sets the primary and ring tokens to the \
                                   destructive colour.",
                    files = sources!["examples/subtree.rs", "examples/subtree.css"]
                ) {
                    SubtreeTokens()
                }
                Callout(kind = CalloutKind::Warning, title = "Overriding on :root") {
                    Prose(text = "The provider's sheet is installed after \
                                  `app().with_stylesheet(…)`, so your `:root` rules lose on \
                                  order. Pass values through `with_css` or use a more specific \
                                  selector.")
                }
            }
            Section(
                title = "The gallery's own themes",
                description = "Each theme is three CSS files."
            ) {
                Prose(text = "Each gallery theme is a folder in `assets/themes`. `light.css` and \
                              `dark.css` are declaration lists passed to `Theme::with_css`. \
                              `extras.css` holds component rules that apply while the theme is \
                              active, such as Brutalist's hard shadows. Picking a theme here \
                              switches the whole gallery.")
                GalleryThemePicker()
                ThemeFiles()
                row(class = "doc-row") {
                    PageLink(to = "tools/themes") {"Theme gallery"}
                    PageLink(to = "tools/theme-builder") {"Theme builder"}
                    PageLink(to = "tokens") {"All tokens"}
                }
            }
        }
    }
}

/// Buttons that switch the gallery's theme and scheme.
#[component]
fn GalleryThemePicker() -> impl IntoView {
    let state = use_theme_state();
    let dark = Signal::derive_local(move || state.scheme.get().wants_dark());

    view! {
        column(class = "theming-picker") {
            box(class = "theming-picker__grid") {
                {THEMES
                    .iter()
                    .map(|theme| view! { ThemeChoice(theme = theme, dark = dark) }.into_view())
                    .collect::<Vec<_>>()}
            }
            row(class = "doc-row") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| state.scheme.set(ColorScheme::Light)
                ) {
                    Lucide(icon = lucide::SUN)
                    "Light"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| state.scheme.set(ColorScheme::Dark)
                ) {
                    Lucide(icon = lucide::MOON)
                    "Dark"
                }
            }
        }
    }
}

/// One theme in the picker: its palette and its name.
#[component]
fn ThemeChoice(
    theme: &'static GalleryTheme,
    #[prop(into)] dark: Signal<bool, LocalStorage>,
) -> impl IntoView {
    let state = use_theme_state();
    let active = move || state.theme.get().id == theme.id;
    let colours = Memo::new(move |_| {
        swatch(if dark.get() {
            theme.dark_css()
        } else {
            theme.light_css()
        })
    });
    let dot = move |pick: fn(&Swatch) -> String| move || Some(colours.with(pick));

    view! {
        control(
            class = "theming-choice",
            attr:data-active = move || active().then(|| "true".to_owned()),
            a11y:role = Role::RadioButton,
            a11y:label = theme.name,
            a11y:description = theme.description,
            a11y:selected = active,
            on:click = move |_| state.theme.set(theme)
        ) {
            row(
                class = "theming-choice__palette",
                style:background-color = dot(|c| c.background.clone()),
                style:border-color = dot(|c| c.border.clone())
            ) {
                {[
                    dot(|c| c.primary.clone()),
                    dot(|c| c.foreground.clone()),
                    dot(|c| c.tones[0].clone()),
                ]
                .into_iter()
                .map(|fill| view! {
                    box(class = "theming-choice__dot", style:background-color = fill)
                }.into_view())
                .collect::<Vec<_>>()}
            }
            text(class = "theming-choice__name") {{theme.name}}
        }
    }
}

/// The active theme's three files.
#[component]
fn ThemeFiles() -> impl IntoView {
    let state = use_theme_state();
    view! {
        // Keyed by the theme, so a switch builds the code blocks again with the new text.
        for theme in move || vec![state.theme.get()], key = |theme: &&GalleryTheme| theme.id {
            Tabs(default_value = "light", label = "Theme files", class = "theming-files") {
                TabsList(variant = TabsListVariant::Line) {
                    TabsTrigger(value = "light") {"light.css"}
                    TabsTrigger(value = "dark") {"dark.css"}
                    TabsTrigger(value = "extras") {"extras.css"}
                }
                TabsContent(value = "light") {
                    CodeBlock(code = theme.light, lang = Lang::Css, max_lines = 22_usize)
                }
                TabsContent(value = "dark") {
                    CodeBlock(code = theme.dark, lang = Lang::Css, max_lines = 22_usize)
                }
                TabsContent(value = "extras") {
                    CodeBlock(code = extras(theme), lang = Lang::Css, max_lines = 22_usize)
                }
            }
        }
    }
}

/// A theme's extras, or a note when it has none.
fn extras(theme: &GalleryTheme) -> String {
    if theme.extras.trim().is_empty() {
        format!(
            "/* {} restyles no component: its tokens are enough. */",
            theme.name
        )
    } else {
        theme.extras.to_owned()
    }
}

const PROVIDER: &str = r#"use zgui_ui_tokens::prelude::*;

let scheme = RwSignal::new_local(ColorScheme::System);

view! {
    ThemeProvider(
        light = Preset::Ocean.light(),
        dark = Preset::Midnight.dark(),
        scheme = scheme
    ) {
        App()
    }
}"#;

const PROVIDER_PROPS: &[&[&str]] = &[
    &["light", "Signal<Theme, LocalStorage>", "Theme::light()"],
    &["dark", "Signal<Theme, LocalStorage>", "Theme::dark()"],
    &[
        "scheme",
        "Signal<ColorScheme, LocalStorage>",
        "ColorScheme::System",
    ],
    &["children", "Children", "required"],
];
