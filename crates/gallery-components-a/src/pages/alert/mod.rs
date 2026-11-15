//! The Alert page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::actions::AlertActionsProps;
use examples::demo::AlertDemoProps;
use examples::icons::AlertIconsProps;
use examples::live::AlertLiveProps;
use examples::tones::AlertTonesProps;
use examples::variants::AlertVariantsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const ALERT: &[PropDoc] = &[
    prop!(
        "variant",
        "AlertVariant",
        "Default",
        "Default or Destructive. Destructive only changes the text colour."
    ),
    prop!(
        "live",
        "bool",
        "true",
        "Announces the alert when it appears. Pass false for alerts shown from the start."
    ),
    prop!(
        "icon",
        "bool",
        "true",
        "Draws the variant's icon (info circle or warning triangle)."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the alert's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "An optional icon, then AlertTitle and AlertDescription."
    ),
];

const PARTS: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "The text. AlertTitle is a single line; AlertDescription wraps."
    ),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Alert",
            lead = "Displays a callout for user attention.",
            trail = vec!["Components", "Feedback"],
            crates = vec!["zgui-ui::alert"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { AlertDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Variants", description = "Default and Destructive.", files = sources!["examples/variants.rs", "examples/stack.css"]) {
                    AlertVariants()
                }
                Example(title = "Custom icons", description = "Set `icon = false` and add a Lucide icon with the `zui-alert__icon` class as the first child.", files = sources!["examples/icons.rs", "examples/stack.css"]) {
                    AlertIcons()
                }
                Example(title = "Actions and dismissal", description = "Buttons in the description and a close button in the corner.", files = sources!["examples/actions.rs", "examples/actions.css"]) {
                    AlertActions()
                }
                Example(title = "Tones", description = "Success, warning and info tones added with classes and theme tokens.", files = sources!["examples/tones.rs", "examples/tones.css"]) {
                    AlertTones()
                }
                Example(title = "In response to an action", description = "Type a username and press Save. Screen readers announce the alert when it appears.", files = sources!["examples/live.rs", "examples/live.css"], min_height = "260px") {
                    AlertLive()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ALERT, caption = "Alert")
                PropsTable(props = PARTS, caption = "AlertTitle · AlertDescription")
            }
            Section(title = "Accessibility") {
                Prose(text = "An alert is a polite live region by default, so it is announced when it appears. Pass `live = false` for alerts that are on the page from the start. The built-in icon is hidden from screen readers.")
                Callout(kind = CalloutKind::Note, title = "Alert or toast?") {
                    Prose(text = "Use an alert for a condition that stays until it is resolved, and a toast for a short confirmation.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Alert(variant = AlertVariant::Destructive) {
        AlertTitle {"Your card expires this month"}
        AlertDescription {"Update it before the next invoice."}
    }
}"#;
