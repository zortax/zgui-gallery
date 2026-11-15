//! The Progress page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::ProgressControlledProps;
use examples::demo::ProgressDemoProps;
use examples::indeterminate::ProgressIndeterminateProps;
use examples::steps::ProgressStepsProps;
use examples::storage::ProgressStorageProps;
use examples::styled::ProgressStyledProps;
use examples::upload::ProgressUploadProps;
use examples::values::ProgressValuesProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "value",
        "Signal<Option<f64>>",
        "None",
        "The progress, from 0 to max. None shows an indeterminate bar."
    ),
    prop!(
        "max",
        "f64",
        "100.0",
        "The maximum value. Values outside 0..=max are clamped."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the bar's own. The fill is the .zui-progress__fill child."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Progress",
            lead = "Displays an indicator showing the completion progress of a task, typically displayed as a progress bar.",
            trail = vec!["Components", "Feedback"],
            crates = vec!["zgui-ui::progress"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/progress.css"]) { ProgressDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "`value` is a signal. Changes to it animate with a CSS transition.")
            }
            Section(title = "Examples") {
                Example(title = "Values", description = "Bars with labels and percentages.", files = sources!["examples/values.rs", "examples/progress.css"]) {
                    ProgressValues()
                }
                Example(title = "Indeterminate", description = "Without a value, for work of unknown length.", files = sources!["examples/indeterminate.rs", "examples/progress.css"]) {
                    ProgressIndeterminate()
                }
                Example(title = "Driven by buttons", description = "Buttons that change the value.", files = sources!["examples/controlled.rs", "examples/controlled.css"]) {
                    ProgressControlled()
                }
                Example(title = "Upload", description = "Press Upload to start a simulated transfer.", files = sources!["examples/upload.rs", "examples/upload.css"]) {
                    ProgressUpload()
                }
                Example(title = "Custom maximum", description = "`max` set to the number of steps.", files = sources!["examples/steps.rs", "examples/steps.css"]) {
                    ProgressSteps()
                }
                Example(title = "Storage", description = "A storage meter in a card.", files = sources!["examples/storage.rs", "examples/storage.css"]) {
                    ProgressStorage()
                }
                Example(title = "Custom styles", description = "Custom height, colours and a gradient fill.", files = sources!["examples/styled.rs", "examples/styled.css"]) {
                    ProgressStyled()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "Progress")
            }
            Section(title = "Accessibility") {
                Prose(text = "The bar reports its value and range to screen readers; an indeterminate bar reports no value. Give every bar a `label`.")
                Callout(kind = CalloutKind::Tip, title = "Progress or spinner?") {
                    Prose(text = "Use a progress bar when the amount of work done is known, and a spinner when it is not.")
                    row(class = "doc-row") { PageLink(to = "spinner") {"Spinner"} }
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let done = RwSignal::new_local(Some(35.0));

view! {
    Progress(value = done, label = "Upload")
}"#;
