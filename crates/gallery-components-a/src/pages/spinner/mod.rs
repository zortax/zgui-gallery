//! The Spinner page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::button::SpinnerInButtonProps;
use examples::colors::SpinnerColorsProps;
use examples::demo::SpinnerDemoProps;
use examples::empty::SpinnerEmptyProps;
use examples::input::SpinnerInInputProps;
use examples::sizes::SpinnerSizesProps;
use examples::steps::SpinnerStepsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "label",
        "String",
        "\"Loading\"",
        "The accessible name, such as \"Saving\" or \"Searching\"."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the spinner's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Spinner",
            lead = "An indicator that can be used to show a loading state.",
            trail = vec!["Components", "Feedback"],
            crates = vec!["zgui-ui::spinner"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/spinner.css"]) { SpinnerDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "When you know how much of the work is done, use `Progress` instead.")
            }
            Section(title = "Examples") {
                Example(title = "Sizes", description = "16px by default. Resize with a class.", files = sources!["examples/sizes.rs", "examples/spinner.css"]) {
                    SpinnerSizes()
                }
                Example(title = "Colours", description = "The spinner uses `currentColor`.", files = sources!["examples/colors.rs", "examples/spinner.css"]) {
                    SpinnerColors()
                }
                Example(title = "Buttons and badges", description = "Spinners in buttons and badges.", files = sources!["examples/button.rs", "examples/spinner.css"]) {
                    SpinnerInButton()
                }
                Example(title = "Input group", description = "Spinners inside input groups.", files = sources!["examples/input.rs", "examples/input.css"]) {
                    SpinnerInInput()
                }
                Example(title = "Empty state", description = "A spinner in an Empty.", files = sources!["examples/empty.rs", "examples/spinner.css"]) {
                    SpinnerEmpty()
                }
                Example(title = "Pipeline", description = "Press Run pipeline.", files = sources!["examples/steps.rs", "examples/steps.css"]) {
                    SpinnerSteps()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "Spinner")
            }
            Section(title = "Accessibility") {
                Prose(text = "A spinner is announced as a busy status with its `label`. Replace the default \"Loading\" with something specific when there are several on screen.")
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Spinner(label = "Saving")
}"#;
