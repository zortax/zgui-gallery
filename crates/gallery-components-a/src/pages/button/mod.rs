//! The Button page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::ButtonDemoProps;
use examples::icons::ButtonWithIconsProps;
use examples::loading::ButtonLoadingProps;
use examples::sizes::ButtonSizesProps;
use examples::styled::ButtonStyledProps;
use examples::variants::ButtonVariantsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "variant",
        "ButtonVariant",
        "Default",
        "The visual style: Default, Secondary, Destructive, Outline, Ghost or Link."
    ),
    prop!(
        "size",
        "ButtonSize",
        "Md",
        "The height and padding: Xs, Sm, Md, Lg, or one of the square Icon sizes."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Removes the button from the focus order and ignores presses."
    ),
    prop!(
        "node_ref",
        "NodeRef",
        "—",
        "Binds the button element, for focus or geometry."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the button's own."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes and listeners, for example on:click or a11y:label."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The label, icons or a spinner."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Enter"],
        action: "Presses the focused button.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "Presses the focused button on release.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus to the next control.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Button",
            lead = "Displays a button or a component that looks like a button.",
            trail = vec!["Components", "Actions"],
            crates = vec!["zgui-ui::button"]
        ) {
            Example(files = sources!["examples/demo.rs"]) { ButtonDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Variants", description = "Six visual styles.", files = sources!["examples/variants.rs"]) {
                    ButtonVariants()
                }
                Example(title = "Sizes", description = "Four text sizes and four square sizes for icon buttons.", files = sources!["examples/sizes.rs"]) {
                    ButtonSizes()
                }
                Example(title = "With icons", description = "An icon before or after the label.", files = sources!["examples/icons.rs"]) {
                    ButtonWithIcons()
                }
                Example(title = "Loading", description = "A spinner inside a disabled button.", files = sources!["examples/loading.rs"]) {
                    ButtonLoading()
                }
                Example(title = "Custom styles", description = "A button restyled with a class.", files = sources!["examples/styled.rs", "examples/styled.css"]) {
                    ButtonStyled()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "Button")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Accessibility") {
                Prose(text = "A button is announced by its text. Give icon-only buttons an `a11y:label`.")
                Callout(kind = CalloutKind::Tip, title = "Link or button?") {
                    Prose(text = "The Link variant only looks like a link. Use it for actions in running text, not for navigation.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Button(variant = ButtonVariant::Outline, on:click = move |_| save()) {"Save"}
}"#;
