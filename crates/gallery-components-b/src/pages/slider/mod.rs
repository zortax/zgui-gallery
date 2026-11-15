//! The Slider page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::SliderDemoProps;
use examples::disabled::SliderDisabledProps;
use examples::label::SliderLabelProps;
use examples::range::SliderRangeProps;
use examples::signal::SliderSignalProps;
use examples::steps::SliderStepsProps;
use examples::styled::SliderStyledProps;
use examples::text::SliderTextProps;
use examples::uncontrolled::SliderUncontrolledProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const PROPS: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<f64>",
        "Unbound",
        "The value, when controlled. An RwSignal<f64> binds both ways; Binding::controlled(read, write) can clamp or reject each move."
    ),
    prop!(
        "default_value",
        "f64",
        "0.0",
        "The initial value when uncontrolled. Snapped to the range and step."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<f64>>",
        "None",
        "Called with the new value on every move."
    ),
    prop!("min", "f64", "0.0", "The minimum value."),
    prop!("max", "f64", "100.0", "The maximum value."),
    prop!(
        "step",
        "f64",
        "1.0",
        "The increment values snap to."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the slider."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "Accessible name of the slider."
    ),
    prop!(
        "labelled_by",
        "Option<NodeRef>",
        "None",
        "The element whose text names the slider."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the slider, for a Label's control."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the slider's own (zui-slider). The parts are .zui-slider__track, __range and __thumb."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["→", "↑"],
        action: "Increases the value by one step.",
    },
    KeyDoc {
        keys: &["←", "↓"],
        action: "Decreases the value by one step.",
    },
    KeyDoc {
        keys: &["PageUp", "PageDown"],
        action: "Increases or decreases by ten steps.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Sets the minimum or maximum value.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Moves to the next control.",
    },
];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Slider",
            lead = "An input for picking a value within a range.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::slider"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { SliderDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "With a label", description = "A `Label` with the current value beside it.", files = sources!["examples/label.rs", "examples/label.css"]) {
                    box(class = "b-preview") { SliderLabel() }
                }
                Example(title = "Range and step", description = "`min`, `max` and `step` set the scale.", files = sources!["examples/steps.rs", "examples/rows.css"]) {
                    box(class = "b-preview b-preview--md") { SliderSteps() }
                }
                Example(title = "Disabled", files = sources!["examples/disabled.rs", "examples/rows.css"]) {
                    box(class = "b-preview") { SliderDisabled() }
                }
                Example(title = "Uncontrolled", description = "Starts from `default_value`. `on_change` reports every move.", files = sources!["examples/uncontrolled.rs", "examples/rows.css"]) {
                    box(class = "b-preview") { SliderUncontrolled() }
                }
                Example(title = "Shared signal", description = "A slider, a number field and preset buttons share an `RwSignal`.", files = sources!["examples/signal.rs", "examples/signal.css"]) {
                    SliderSignal()
                }
                Example(title = "Price range", description = "Two sliders with `Binding::controlled` form a range. The parent keeps the minimum at least $10 below the maximum.", files = sources!["examples/range.rs", "examples/range.css"]) {
                    SliderRange()
                }
                Example(title = "Reading settings", description = "Three sliders adjust the text below.", files = sources!["examples/text.rs", "examples/text.css"]) {
                    SliderText()
                }
                Example(title = "Custom styles", description = "A thicker track, a gradient range and a square thumb.", files = sources!["examples/styled.rs", "examples/styled.css"]) {
                    box(class = "b-preview") { SliderStyled() }
                }
            }
            Section(title = "API reference") {
                PropsTable(props = PROPS, caption = "Slider")
                Callout(kind = CalloutKind::Note, title = "Limitations") {
                    Prose(text = "In zgui-ui 0.1 a `Slider` is horizontal with a single thumb. For a range, combine two sliders as in the price range example. `min`, `max` and `step` are fixed when the slider is built.")
                }
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The slider reports its value, range and step. Name it with `label` or `labelled_by`, and show the value as text when the unit matters.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let volume = RwSignal::new_local(40.0);

view! {
    Slider(value = volume, min = 0.0, max = 100.0, step = 5.0, label = "Volume")
}"#;
