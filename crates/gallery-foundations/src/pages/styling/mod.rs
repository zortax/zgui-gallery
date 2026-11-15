//! The Styling & variants page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use crate::parts::RefTableProps;
use examples::bindings::StyleBindingsProps;
use examples::class_toggles::ClassTogglesProps;
use examples::forwarding::ForwardedChipsProps;
use examples::overrides::OverrideButtonProps;
use examples::scoped::ScopedMeterProps;
use examples::variants::TagMatrixProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Styling & variants",
            lead = "Style elements with CSS: application sheets, scoped component sheets, typed \
                    variants, reactive classes and inline bindings, all built on design tokens.",
            trail = vec!["Getting started"],
            crates = vec!["zgui::css!", "zgui::style!", "zgui::variants!"]
        ) {
            Section(
                title = "Style sheets",
                description = "Write CSS once for the whole application."
            ) {
                Prose(text = "`css!` returns a `&'static str` and checks brackets, quotes, \
                              comments and blocks at compile time. Unknown properties and \
                              invalid values are dropped at run time and logged under the \
                              `zgui::css` tracing target. CSS has no line comments, so use `/* … \
                              */`.")
                CodeBlock(code = APP_SHEET, lang = Lang::Rust, title = "main.rs")
                Prose(text = "Element names (`row`, `text`, `control`) work as selectors. \
                              `:root` is the window's root element; set the background, text \
                              colour and font family there. The framework's user-agent sheet \
                              only sets each element's default `display`.")
            }
            Section(
                title = "Sheets in files",
                description = "Keep larger sheets in a CSS file next to the component."
            ) {
                Prose(text = "`install_stylesheet(name, css)` installs a sheet once per window \
                              and does nothing when called again with the same name and text, so \
                              it can sit in the component body. Embed the file with \
                              `include_str!`.")
                CodeBlock(code = SHEET_FILE, lang = Lang::Rust)
                RefTable(
                    columns = "minmax(230px, auto) 1fr",
                    head = &["Function", "Use"],
                    rows = SHEET_FUNCTIONS,
                    label = "Installing sheets"
                )
                Callout(kind = CalloutKind::Tip, title = "Name sheets after their owner") {
                    Prose(text = "Sheet names are global to the window, so prefix them \
                                  (`myapp-meter`). To change a sheet, replace it under the same \
                                  name. Removing and re-adding moves it to the end of the \
                                  cascade.")
                }
            }
            Section(
                title = "Scoped component styles",
                description = "style! rewrites :scope to a generated class."
            ) {
                Prose(text = "`style! { pub MeterStyle => \":scope { … }\" }` declares a type \
                              with a generated `CLASS` and the `CSS` with `:scope` replaced by \
                              that class. Install `CSS` and put `CLASS` on the root element. \
                              Forgetting either leaves the component unstyled without an error.")
                Example(
                    title = "A meter with its own sheet",
                    description = "The fill width is an inline style. The red state is an \
                                   attribute selected by the scoped sheet.",
                    files = sources!["examples/scoped.rs"]
                ) {
                    ScopedMeter()
                }
            }
            Section(
                title = "Variants",
                description = "Visual options as enums."
            ) {
                Prose(text = "`variants!` generates an enum per axis (`TagVariants` with a \
                              `tone` axis gives `TagTone`), a `classes()` list and \
                              `data_attributes()` with a `data-<axis>` pair per axis. zgui-ui \
                              components use it for their `variant` and `size` props.")
                Example(
                    title = "Tone and size",
                    description = "Four tones in three sizes from one component.",
                    files = sources!["examples/variants.rs", "examples/variants.css"]
                ) {
                    TagMatrix()
                }
            }
            Section(
                title = "Classes",
                description = "Fixed classes and reactive toggles."
            ) {
                Prose(text = "`class = \"a b\"` adds fixed classes and can be repeated. It isn't \
                              reactive. `class:name = value` adds or removes one class from a \
                              `bool`, signal or closure. For state that changes often, prefer \
                              class toggles over inline styles.")
                Example(
                    title = "Class toggles",
                    description = "The sheet decides what each class does.",
                    files = sources!["examples/class_toggles.rs", "examples/class_toggles.css"]
                ) {
                    ClassToggles()
                }
                Callout(kind = CalloutKind::Warning) {
                    Prose(text = "A `class:` name can't contain `--`. For a state with several \
                                  values, use `attr:data-state = move || …` and select \
                                  `[data-state=\"open\"]`.")
                }
            }
            Section(
                title = "Inline styles, custom properties and attributes",
                description = "Reactive style, custom property and attribute bindings."
            ) {
                Prose(text = "`style:property` sets an inline declaration. `var:--name` sets a \
                              custom property that descendants inherit and the sheet reads with \
                              `var()`. `attr:name` sets an attribute for selectors. All three \
                              take `Option<String>`; `None` removes the value.")
                Example(
                    title = "Style bindings",
                    description = "The hue is a custom property, the radius an inline style and \
                                   the depth an attribute.",
                    files = sources!["examples/bindings.rs", "examples/bindings.css"]
                ) {
                    StyleBindings()
                }
                Prose(text = "`state:` sets an engine state (`checked`, `disabled`, `open`, \
                              `invalid`, …) that selectors match as a pseudo-class. \
                              `custom_state:picked` sets your own state, matched by \
                              `:state(picked)`. `:hover`, `:active`, `:focus-visible` and \
                              `:focus-within` need no Rust.")
            }
            Section(
                title = "Forwarding attributes",
                description = "Pass the caller's attributes through to an element."
            ) {
                Prose(text = "Namespaced attributes on a component call (`on:`, `a11y:`, `var:`, \
                              `attr:`, `style:`, `class:`) are collected into an `Attrs` bundle. \
                              Receive it with `#[prop(attrs)]` and apply it with `{..attrs}`. \
                              Entries apply in order, so placing the bundle last lets the caller \
                              override. Listeners from both sides run.")
                Example(
                    title = "Forwarded attributes",
                    description = "Each chip gets a listener and a hue from the caller. The last \
                                   also gets a class, a description and a data attribute.",
                    files = sources!["examples/forwarding.rs", "examples/forwarding.css"]
                ) {
                    ForwardedChips()
                }
            }
            Section(
                title = "Tokens",
                description = "Use theme tokens for colours, lengths and durations."
            ) {
                Prose(text = "zgui-ui's `ThemeProvider` sets the `--zui-*` custom properties on \
                              `:root`. Use them in your sheets to follow the theme and colour \
                              scheme. Mix in-between colours with `color-mix()`.")
                CodeBlock(code = TOKEN_CSS, lang = Lang::Css)
                row(class = "doc-row") {
                    PageLink(to = "tokens") {"All tokens"}
                    PageLink(to = "theming") {"Theming"}
                }
            }
            Section(
                title = "Overriding components",
                description = "Restyle zgui-ui components from your own sheets."
            ) {
                Prose(text = "Component sheets are installed on first use, usually **after** \
                              yours, so a rule with equal specificity loses. Double your class \
                              (`.mine.mine`) to beat a base rule, and add the variant attribute \
                              to beat a variant rule. Setting a token on the element is often \
                              simpler.")
                Example(
                    title = "Restyling a button",
                    description = "Four approaches to the same blue fill and pill shape.",
                    files = sources!["examples/overrides.rs", "examples/overrides.css"]
                ) {
                    OverrideButton()
                }
            }
            Section(
                title = "What CSS supports",
                description = "Most web CSS works, with a few gaps."
            ) {
                RefTable(
                    columns = "minmax(150px, auto) 1fr",
                    head = &["Area", "Supported"],
                    rows = SUPPORT,
                    code = 0_usize,
                    label = "CSS support"
                )
                Callout(kind = CalloutKind::Warning, title = "Not available") {
                    Prose(text = "`:has()` drops the whole rule; set a class from the view \
                                  instead. `background-size` and `background-position` parse but \
                                  have no effect. Masks, counters and `@container` aren't \
                                  supported. Use `--zgui-fill` and `--zgui-stroke` instead of \
                                  `fill` and `stroke`. There is no `prefers-reduced-motion`.")
                }
            }
        }
    }
}

const APP_SHEET: &str = r#"const SHEET: &str = css!(
    ":root {
        background-color: var(--zui-color-background);
        color: var(--zui-color-foreground);
        font-family: var(--zui-type-family-sans);
    }
    .card { gap: 8px; padding: 16px; border-radius: var(--zui-radius-lg); }
    .card:hover { background-color: var(--zui-color-accent); }"
);

app().with_stylesheet(SHEET).run(|| view! { App() })"#;

const SHEET_FILE: &str = r#"#[component]
pub fn Meter(fraction: Signal<f64>) -> impl IntoView {
    // Installed once per window, however many meters there are.
    install_stylesheet("myapp-meter", include_str!("meter.css"));
    view! {
        box(class = "meter") {
            box(
                class = "meter__fill",
                style:width = move || Some(format!("{}%", fraction.get() * 100.0))
            )
        }
    }
}"#;

const SHEET_FUNCTIONS: &[&[&str]] = &[
    &[
        "install_stylesheet(name, css)",
        "Fixed component rules. Same name and text is a no-op; new text replaces the sheet in \
         place.",
    ],
    &[
        "remove_stylesheet(name)",
        "Removes an optional sheet, such as a high-contrast override.",
    ],
    &[
        "Stylesheet::install(name, css)",
        "Sheets that change at run time, such as a theme. Dropping the returned guard removes \
         the sheet; `replace(css)` swaps its text.",
    ],
    &[
        "App::with_stylesheet(css)",
        "The application sheet. A second call replaces the first.",
    ],
];

const TOKEN_CSS: &str = r#".panel {
    gap: var(--zui-space-md);
    padding: var(--zui-space-lg);
    border: 1px solid var(--zui-color-border);
    border-radius: var(--zui-radius-lg);
    background-color: var(--zui-color-card);
    color: var(--zui-color-card-foreground);
    box-shadow: var(--zui-shadow-sm);
    transition: background-color var(--zui-motion-duration-fast) var(--zui-motion-ease-standard);
}

.panel:hover {
    background-color: color-mix(in oklab, var(--zui-color-accent) 60%, var(--zui-color-card));
}"#;

const SUPPORT: &[&[&str]] = &[
    &[
        "Layout",
        "Block, flex, grid with template areas, positioning, `display: contents`, \
        intrinsic sizes, `aspect-ratio`, `calc()`.",
    ],
    &[
        "Painting",
        "Colours in every CSS function including `oklch()` and `color-mix()`, \
        gradients, borders, radii, `box-shadow`, `text-shadow`, `outline`.",
    ],
    &[
        "Compositing",
        "`opacity`, `filter`, `backdrop-filter`, `mix-blend-mode`, `clip-path`, \
        `z-index`, transforms.",
    ],
    &[
        "Motion",
        "Transitions and `@keyframes` with every longhand; animation and transition \
        events.",
    ],
    &[
        "Selectors",
        "Classes, ids, attributes with every operator, combinators, structural \
        pseudo-classes, `:is()`, `:where()`, `:not()`, `:state()`, `::before`, `::after`.",
    ],
    &[
        "Media",
        "`@media` on width, height, aspect ratio, resolution and \
        `prefers-color-scheme`.",
    ],
];
