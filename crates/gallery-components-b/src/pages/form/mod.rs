//! The Form page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::basic::FormBasicProps;
use examples::confirm::FormConfirmProps;
use examples::controls::FormControlsProps;
use examples::demo::FormDemoProps;
use examples::saving::FormSavingProps;
use examples::shipping::FormShippingProps;
use examples::timing::FormTimingProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FORM_PROPS: &[PropDoc] = &[
    prop!(
        "on_submit",
        "Option<UnsyncCallback<()>>",
        "None",
        "Called on submit when all fields are valid."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "Accessible name of the form."
    ),
    prop!(
        "submit_on_enter",
        "bool",
        "true",
        "Whether Enter in a single-line field submits. Enter in a Textarea always inserts a line break."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the form element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the form's own (zui-form)."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "FormFields, a FormSubmit and any other content."
    ),
];

const FIELD_PROPS: &[PropDoc] = &[
    prop!(
        "name",
        "String",
        "—",
        "The field name, written to data-field."
    ),
    prop!(
        "validate",
        "Option<Validator>",
        "None",
        "A closure that returns an error message or None. Re-runs when a signal it reads changes. Without it, the field is always valid."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the field's own."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "Usually a FormItem with a label, control, description and message."
    ),
];

const ITEM_PROPS: &[PropDoc] = &[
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
        "FormItem: the parts of a field, stacked. FormLabel: names the control and focuses it on press. FormDescription: the hint shown while valid."
    ),
];

const MESSAGE_PROPS: &[PropDoc] = &[
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the message's own."
    ),
    prop!(
        "children",
        "Option<Children>",
        "None",
        "Extra content shown with the error message."
    ),
];

const SUBMIT_PROPS: &[PropDoc] = &[
    prop!("variant", "ButtonVariant", "Default", "Any Button variant."),
    prop!("size", "ButtonSize", "Md", "Any Button size."),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Use while a submit is in progress. Do not disable it for an invalid form, since pressing it shows the errors."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the button element."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The label, or a spinner while saving."
    ),
];

const CONTEXT_PROPS: &[PropDoc] = &[
    prop!(
        "use_form_field()",
        "Option<FormFieldContext>",
        "—",
        "The enclosing FormField, or None."
    ),
    prop!(
        "FormFieldContext::control()",
        "NodeRef",
        "—",
        "Bind as the control's node_ref so the label and a failed submit can focus it."
    ),
    prop!(
        "FormFieldContext::attrs()",
        "Attrs",
        "—",
        "Spread onto the control. Sets the invalid state and links the label and message."
    ),
    prop!(
        "FormFieldContext::shown_error()",
        "Option<String>",
        "—",
        "The error, once the field has been left or the form submitted."
    ),
    prop!(
        "FormFieldContext::error()",
        "Option<String>",
        "—",
        "The current error, whether shown or not."
    ),
    prop!(
        "FormFieldContext::is_touched()",
        "bool",
        "—",
        "Whether the field has lost focus at least once."
    ),
    prop!(
        "FormContext::current()",
        "Option<FormContext>",
        "—",
        "The enclosing Form, or None."
    ),
    prop!(
        "FormContext::submit()",
        "bool",
        "—",
        "Submits like FormSubmit. Returns whether on_submit ran."
    ),
    prop!(
        "FormContext::reset()",
        "()",
        "—",
        "Clears the submitted and touched state."
    ),
    prop!(
        "FormContext::was_submitted() · is_valid()",
        "bool",
        "—",
        "Whether a submit was attempted, and whether all fields are valid."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Enter"],
        action: "Submits from a single-line field (unless submit_on_enter is false). Inserts a line break in a Textarea.",
    },
    KeyDoc {
        keys: &["Shift+Enter"],
        action: "Does not submit.",
    },
    KeyDoc {
        keys: &["Tab"],
        action: "Leaves the field and marks it touched, so its error can show.",
    },
];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Form",
            lead = "Form fields with validation, error messages and submission.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::form"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { FormDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "How it works") {
                Prose(text = "Each `FormField` takes a `Validator`: a closure over your signals that returns an error message or `None`. It re-runs when those signals change.")
                Prose(text = "To connect a control, call `use_form_field()`, bind `FormFieldContext::control()` as its `node_ref` and spread `FormFieldContext::attrs()` onto it. `FormLabel`, `FormDescription` and `FormMessage` find their field automatically.")
                Prose(text = "Errors show after a field loses focus or after a submit. `FormSubmit` shows all errors, then runs `on_submit` or focuses the first invalid field.")
            }
            Section(title = "Examples") {
                Example(title = "One field", description = "One rule, one control connected with `use_form_field`, and a submit button.", files = sources!["examples/basic.rs"]) {
                    box(class = "b-preview") { FormBasic() }
                }
                Example(title = "Shipping address", description = "Required fields, a country-dependent postcode rule and an optional `Textarea` with a length limit. Submit it empty to see the errors.", files = sources!["examples/shipping.rs", "examples/shipping.css"]) {
                    FormShipping()
                }
                Example(title = "When messages show", description = "Shows the field state live. The error exists from the start but only shows after the field is left or the form is submitted.", files = sources!["examples/timing.rs", "examples/timing.css"]) {
                    FormTiming()
                }
                Example(title = "Rules across fields", description = "A rule can read any signal. The confirmation re-checks when either address changes.", files = sources!["examples/confirm.rs"]) {
                    box(class = "b-preview") { FormConfirm() }
                }
                Example(title = "Other controls", description = "`InputOtp`, `Textarea` and `Checkbox` connect the same way as `Input`.", files = sources!["examples/controls.rs", "examples/controls.css"]) {
                    FormControls()
                }
                Example(title = "Saving and reset", description = "`FormSubmit` disabled with a spinner while saving. Reset clears the values and calls `FormContext::reset`.", files = sources!["examples/saving.rs", "examples/saving.css"]) {
                    FormSaving()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = FORM_PROPS, caption = "Form")
                PropsTable(props = FIELD_PROPS, caption = "FormField")
                PropsTable(props = ITEM_PROPS, caption = "FormItem · FormLabel · FormDescription")
                PropsTable(props = MESSAGE_PROPS, caption = "FormMessage")
                PropsTable(props = SUBMIT_PROPS, caption = "FormSubmit")
                PropsTable(props = CONTEXT_PROPS, caption = "Contexts and helpers")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "`FormLabel` names the control and focuses it on press. The control is described by `FormDescription` while valid and by `FormMessage` (a polite live region) once its error shows. A failed submit focuses the first invalid field.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let email = RwSignal::new_local(String::new());
let rule = Validator::new(move || {
    (!email.get().contains('@')).then(|| "Enter an email address.".to_owned())
});

view! {
    Form(on_submit = UnsyncCallback::new(move |()| subscribe(email.get_untracked()))) {
        FormField(name = "email", validate = rule) {
            FormItem {
                FormLabel {"Email"}
                EmailInput(value = email)
                FormMessage()
            }
        }
        FormSubmit {"Subscribe"}
    }
}

/// A control joins the field it is written inside.
#[component]
fn EmailInput(value: RwSignal<String, LocalStorage>) -> impl IntoView {
    let field = use_form_field();
    let attrs = field.map(FormFieldContext::attrs).unwrap_or_default();
    view! {
        Input(
            value = value,
            node_ref = field.map(FormFieldContext::control).unwrap_or_default(),
            {..attrs}
        )
    }
}"#;
