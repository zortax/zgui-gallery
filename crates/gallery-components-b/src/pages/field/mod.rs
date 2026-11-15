//! The Field page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::checkboxes::FieldCheckboxesProps;
use examples::choices::FieldChoicesProps;
use examples::demo::FieldDemoProps;
use examples::disabled::FieldDisabledProps;
use examples::fieldset::FieldFieldSetProps;
use examples::horizontal::FieldHorizontalProps;
use examples::input::FieldInputProps;
use examples::invalid::FieldInvalidProps;
use examples::label::FieldWithLabelProps;
use examples::separator::FieldSeparatorsProps;
use examples::slider::FieldSliderProps;
use examples::textarea::FieldTextareaProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FIELD_PROPS: &[PropDoc] = &[
    prop!(
        "orientation",
        "FieldOrientation",
        "Vertical",
        "Vertical puts the label above the control. Horizontal puts them on one line, for switches, checkboxes and radios."
    ),
    prop!(
        "invalid",
        "Signal<bool>",
        "false",
        "Shows the label and text in the error colour. Set invalid on the control too."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Dims the label and text and ignores the pointer."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the field's own (zui-field)."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "A label, the control, and a description or error."
    ),
];

const SET_PROPS: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the set's own."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "A FieldLegend, an optional FieldDescription and a FieldGroup of fields. Announced as a group."
    ),
];

const LEGEND_PROPS: &[PropDoc] = &[
    prop!(
        "variant",
        "FieldLegendVariant",
        "Legend",
        "Legend is a section heading. Label is smaller, for a single question with several answers."
    ),
    prop!("class", "Classes", "—", "Classes merged after the legend's own."),
    prop!("children", "Children", "—", "The heading text."),
];

const TEXT_PROPS: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the part's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "The text. Optional on FieldSeparator."
    ),
];

const KEYS: &[KeyDoc] = &[KeyDoc {
    keys: &["Tab"],
    action: "Moves through the controls in order. Field parts are not focusable.",
}];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Field",
            lead = "Labels, descriptions and errors arranged around a control.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::field"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { FieldDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Anatomy") {
                CodeBlock(code = ANATOMY, lang = Lang::Rust)
                Prose(text = "`FieldGroup` stacks fields; nested groups use tighter spacing. `FieldSet` with a `FieldLegend` names a section. `FieldContent` groups a title and description next to the control in a horizontal field.")
            }
            Section(title = "Examples") {
                Example(title = "Input", description = "A label, an input and a description above or below it.", files = sources!["examples/input.rs"]) {
                    box(class = "b-preview") { FieldInput() }
                }
                Example(title = "Textarea", files = sources!["examples/textarea.rs"]) {
                    box(class = "b-preview") { FieldTextarea() }
                }
                Example(title = "With a Label", description = "`FieldLabel` is only text. Use a `Label` with `control` and `labelled_by` to focus and name the control.", files = sources!["examples/label.rs"]) {
                    box(class = "b-preview") { FieldWithLabel() }
                }
                Example(title = "Horizontal", description = "A switch, checkbox or button next to a `FieldContent`.", files = sources!["examples/horizontal.rs"]) {
                    box(class = "b-preview b-preview--md") { FieldHorizontal() }
                }
                Example(title = "Invalid", description = "`invalid` on the `Field` with a `FieldError`. Fix the address to clear it.", files = sources!["examples/invalid.rs"]) {
                    box(class = "b-preview") { FieldInvalid() }
                }
                Example(title = "Disabled", description = "`disabled` on the `Field` dims the label, description and control.", files = sources!["examples/disabled.rs"]) {
                    box(class = "b-preview") { FieldDisabled() }
                }
                Example(title = "Fieldset", description = "A `FieldSet` with a legend and description.", files = sources!["examples/fieldset.rs", "examples/fieldset.css"]) {
                    box(class = "b-preview b-preview--md") { FieldFieldSet() }
                }
                Example(title = "Checkbox list", description = "A checkbox list under a `Label`-variant legend.", files = sources!["examples/checkboxes.rs"]) {
                    box(class = "b-preview") { FieldCheckboxes() }
                }
                Example(title = "Choice cards", description = "Horizontal fields inside a `RadioGroup`, styled as cards.", files = sources!["examples/choices.rs", "examples/choices.css"]) {
                    box(class = "b-preview b-preview--md") { FieldChoices() }
                }
                Example(title = "Separator", description = "`FieldSeparator` with and without a label.", files = sources!["examples/separator.rs"]) {
                    box(class = "b-preview") { FieldSeparators() }
                }
                Example(title = "Slider", description = "A slider with its value next to the title.", files = sources!["examples/slider.rs", "examples/slider.css"]) {
                    box(class = "b-preview") { FieldSlider() }
                }
            }
            Section(title = "API reference") {
                PropsTable(props = FIELD_PROPS, caption = "Field")
                PropsTable(props = SET_PROPS, caption = "FieldSet · FieldGroup · FieldContent")
                PropsTable(props = LEGEND_PROPS, caption = "FieldLegend")
                PropsTable(props = TEXT_PROPS, caption = "FieldLabel · FieldTitle · FieldDescription · FieldError · FieldSeparator")
                Callout(kind = CalloutKind::Note, title = "Field and Form") {
                    Prose(text = "Field is layout only. For validation and submission, use **Form**.")
                    row(class = "doc-row") {
                        PageLink(to = "form") {"Form"}
                    }
                }
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "`Field` and `FieldSet` are announced as groups, and `FieldError` is a polite live region. `FieldLabel` is not linked to the control, so name each control with `label`, `a11y:label`, or a `Label` and `labelled_by`.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Field {
        FieldLabel {"Email"}
        Input(label = "Email", placeholder = "you@example.com")
        FieldDescription {"We only use this to send receipts."}
    }
}"#;

const ANATOMY: &str = r#"FieldSet {
    FieldLegend {"…"}
    FieldDescription {"…"}
    FieldGroup {
        Field {
            FieldLabel {"…"}
            Input()
            FieldDescription {"…"}   // or FieldError {"…"}
        }
        FieldSeparator {"…"}
        Field(orientation = FieldOrientation::Horizontal) {
            Switch()
            FieldContent {
                FieldTitle {"…"}
                FieldDescription {"…"}
            }
        }
    }
}"#;
