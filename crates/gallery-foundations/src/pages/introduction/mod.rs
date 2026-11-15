//! The first page: what zgui and the gallery are, and where to go next.

mod examples;

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use examples::showcase::ReleaseShowcaseProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

/// One card of the "Learn the framework" grid.
struct Topic {
    to: &'static str,
    icon: &'static str,
    title: &'static str,
    text: &'static str,
}

const TOPICS: &[Topic] = &[
    Topic {
        to: "reactivity",
        icon: lucide::ZAP,
        title: "Reactivity",
        text: "Signals, memos, stores, keyed lists and context.",
    },
    Topic {
        to: "styling",
        icon: lucide::PALETTE,
        title: "Styling",
        text: "Stylesheets, scoped styles, typed variants and reactive classes.",
    },
    Topic {
        to: "layout",
        icon: lucide::LAYOUT_DASHBOARD,
        title: "Layout",
        text: "Flexbox, grid with template areas, sizing, positioning and scroll containers.",
    },
    Topic {
        to: "motion",
        icon: lucide::WAYPOINTS,
        title: "Motion",
        text: "Transitions, keyframes, exit animations and frame callbacks.",
    },
    Topic {
        to: "accessibility",
        icon: lucide::ACCESSIBILITY,
        title: "Accessibility",
        text: "Roles, names, relations, focus order, focus traps and keyboard handling.",
    },
    Topic {
        to: "theming",
        icon: lucide::SWATCH_BOOK,
        title: "Theming",
        text: "ThemeProvider, presets, themes written in CSS and nested providers.",
    },
];

/// The quick links at the bottom.
const LINKS: &[(&str, &str, &str, &str)] = &[
    (
        "button",
        lucide::MOUSE_POINTER_CLICK,
        "Components",
        "All zgui-ui components",
    ),
    (
        "blocks/dashboard",
        lucide::PANELS_TOP_LEFT,
        "Blocks",
        "Complete screens to copy",
    ),
    (
        "ecosystem/editor",
        lucide::CODE_XML,
        "Ecosystem",
        "Editor, terminal and flow",
    ),
    (
        "tools/themes",
        lucide::BRUSH,
        "Themes",
        "All gallery themes",
    ),
    ("tools/icons", lucide::SHAPES, "Icons", "1,666 Lucide icons"),
    (
        "tokens",
        lucide::RULER,
        "Tokens",
        "Colours, spacing, type and more",
    ),
];

#[component]
fn Page() -> impl IntoView {
    install_stylesheet(
        "gallery-foundations-introduction",
        include_str!("introduction.css"),
    );

    view! {
        DocPage(
            title = "zgui gallery",
            lead = "Live examples and copyable code for zgui, zgui-ui and their ecosystem: \
                    components, screens built from them, and themes.",
            crates = vec!["zgui", "zgui-ui", "zgui-ui-tokens", "zgui-ui-icons", "zgui-editor",
                "zgui-flow", "zgui-terminal"]
        ) {
            Hero()
            Section(
                title = "Learn the framework",
                description = "One topic per page, with live examples."
            ) {
                box(class = "intro-topics") {
                    {TOPICS
                        .iter()
                        .map(|topic| view! { TopicCard(topic = topic) }.into_view())
                        .collect::<Vec<_>>()}
                }
            }
            Section(
                title = "A taste",
                description = "Components, signals and a derived value in about sixty lines."
            ) {
                Example(files = sources!["examples/showcase.rs", "examples/showcase.css"]) {
                    ReleaseShowcase()
                }
            }
            Section(title = "Reading an example") {
                Prose(text = "Press **Show code** under a preview to see its source files. The \
                              copy button leaves out gallery-only lines, so the copied file \
                              compiles in your own project.")
                Callout(kind = CalloutKind::Tip, title = "Shortcuts") {
                    Prose(text = "`Ctrl+K` searches pages, themes and actions. `Alt+←` and \
                                  `Alt+→` go back and forward. `Ctrl+Shift+T` cycles themes \
                                  and `Ctrl+Shift+L` cycles the colour scheme.")
                }
            }
            Section(title = "Explore") {
                box(class = "intro-links") {
                    {LINKS
                        .iter()
                        .map(|(to, icon, title, text)| view! {
                            QuickLink(to = to, icon = icon, title = title, text = text)
                        }.into_view())
                        .collect::<Vec<_>>()}
                }
            }
        }
    }
}

/// The banner at the top of the page.
#[component]
fn Hero() -> impl IntoView {
    let nav = use_nav();

    view! {
        row(class = "intro-hero") {
            column(class = "intro-hero__text") {
                Badge(variant = BadgeVariant::Outline, class = "intro-hero__badge") {
                    Lucide(icon = lucide::SPARKLES)
                    "zgui 0.1 · zgui-ui 0.1"
                }
                text(class = "intro-hero__title") {
                    "Native interfaces in Rust, written like the web"
                }
                text(class = "intro-hero__lead") {
                    "Components that run once, fine-grained signals, CSS with a cascade and a \
                     GPU renderer. zgui-ui adds accessible, themeable components."
                }
                row(class = "intro-hero__actions") {
                    Button(
                        size = ButtonSize::Lg,
                        on:click = move |_| nav.navigate("installation")
                    ) {
                        // A label in its own element: a bare string beside the icon leaves the
                        // icon both first and last child, and a large button's icon margins
                        // then swallow the gap.
                        text {"Get started"}
                        Lucide(icon = lucide::ARROW_RIGHT)
                    }
                    Button(
                        size = ButtonSize::Lg,
                        variant = ButtonVariant::Outline,
                        on:click = move |_| nav.navigate("button")
                    ) {
                        Lucide(icon = lucide::LAYOUT_GRID)
                        text {"Browse components"}
                    }
                }
            }
            HeroArt()
        }
    }
}

/// A small composition of live components floating on the hero.
#[component]
fn HeroArt() -> impl IntoView {
    let on = RwSignal::new_local(true);
    let level = RwSignal::new_local(64.0);

    view! {
        column(class = "intro-art", a11y:hidden = true) {
            row(class = "intro-art__card intro-art__card--top") {
                Avatar(size = AvatarSize::Sm, label = "Ada") { AvatarFallback {"AL"} }
                column(class = "intro-art__lines") {
                    text(class = "intro-art__name") {"Ada Lovelace"}
                    text(class = "intro-art__meta") {"Pushed 3 commits"}
                }
                Switch(checked = on, size = SwitchSize::Sm, a11y:label = "Follow")
            }
            column(class = "intro-art__card intro-art__card--mid") {
                row(class = "intro-art__row") {
                    Lucide(icon = lucide::VOLUME_2)
                    text(class = "intro-art__name") {"Volume"}
                    spacer()
                    text(class = "intro-art__meta") {{move || format!("{:.0}", level.get())}}
                }
                Slider(value = level, label = "Volume")
            }
            row(class = "intro-art__card intro-art__card--low") {
                Lucide(icon = lucide::CIRCLE_CHECK, size = IconSize::Lg, class = "intro-art__ok")
                column(class = "intro-art__lines") {
                    text(class = "intro-art__name") {"Build passed"}
                    text(class = "intro-art__meta") {"12.4 s · 0 warnings"}
                }
            }
        }
    }
}

/// A card that opens one of the framework pages.
#[component]
fn TopicCard(topic: &'static Topic) -> impl IntoView {
    let nav = use_nav();
    view! {
        control(
            class = "intro-topic",
            a11y:role = Role::Link,
            a11y:label = topic.title,
            a11y:description = topic.text,
            on:click = move |_| nav.navigate(topic.to)
        ) {
            box(class = "intro-topic__icon") {
                Lucide(icon = topic.icon, size = IconSize::Lg)
            }
            text(class = "intro-topic__title") {{topic.title}}
            text(class = "intro-topic__text") {{topic.text}}
            row(class = "intro-topic__more") {
                text {"Read"}
                Lucide(icon = lucide::ARROW_RIGHT, size = IconSize::Sm)
            }
        }
    }
}

/// A compact link to another part of the gallery.
#[component]
fn QuickLink(
    to: &'static str,
    icon: &'static str,
    title: &'static str,
    text: &'static str,
) -> impl IntoView {
    let nav = use_nav();
    view! {
        control(
            class = "intro-link",
            a11y:role = Role::Link,
            a11y:label = title,
            on:click = move |_| nav.navigate(to)
        ) {
            Lucide(icon = icon, size = IconSize::Lg, class = "intro-link__icon")
            column(class = "intro-link__text") {
                text(class = "intro-link__title") {{title}}
                text(class = "intro-link__note") {{text}}
            }
            Lucide(icon = lucide::CHEVRON_RIGHT, class = "intro-link__chevron")
        }
    }
}
