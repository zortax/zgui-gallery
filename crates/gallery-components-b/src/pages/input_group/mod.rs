//! The Input Group page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::block_start::InputGroupBlockStartProps;
use examples::buttons::InputGroupButtonsProps;
use examples::controlled::InputGroupControlledProps;
use examples::demo::InputGroupDemoProps;
use examples::icons::InputGroupIconsProps;
use examples::kbd::InputGroupKbdProps;
use examples::spinner::InputGroupSpinnerProps;
use examples::states::InputGroupStatesProps;
use examples::text::InputGroupTextsProps;
use examples::textarea::InputGroupComposerProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const GROUP_PROPS: &[PropDoc] = &[
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Dims the group and ignores the pointer. Disable the field too, to remove it from the focus order."
    ),
    prop!(
        "invalid",
        "Signal<bool>",
        "false",
        "Shows the error style on the frame. Mark the field invalid too, for assistive technology."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the group's own (zui-input-group)."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "One InputGroupInput or InputGroupTextarea, plus addons."
    ),
];

const ADDON_PROPS: &[PropDoc] = &[
    prop!(
        "align",
        "InputGroupAddonAlign",
        "InlineStart",
        "InlineStart or InlineEnd, or BlockStart and BlockEnd for a full-width row above or below the field."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the addon's own."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "Icons, InputGroupText, InputGroupButton, a Kbd or a Spinner."
    ),
];

const TEXT_PROPS: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after the text's own."),
    prop!(
        "children",
        "Children",
        "—",
        "A unit, prefix or count, in the muted colour."
    ),
];

const BUTTON_PROPS: &[PropDoc] = &[
    prop!(
        "variant",
        "ButtonVariant",
        "Ghost",
        "Any Button variant."
    ),
    prop!(
        "size",
        "InputGroupButtonSize",
        "Xs",
        "Xs (24px) or Sm (30px) for words; IconXs and IconSm for a square icon button."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the button."
    ),
    prop!("class", "Classes", "—", "Classes merged after the button's own."),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes and listeners, such as on:click, or a11y:label for an icon-only button."
    ),
    prop!("children", "Children", "—", "A label, an icon or both."),
];

const FIELD_PROPS: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<String>",
        "Unbound",
        "The text, when controlled. An RwSignal or Binding::controlled(read, write)."
    ),
    prop!(
        "default_value",
        "String",
        "\"\"",
        "The initial text when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<String>>",
        "None",
        "Called with the new text on every change."
    ),
    prop!(
        "placeholder",
        "String",
        "\"\"",
        "Shown while the field is empty."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the field."
    ),
    prop!(
        "invalid",
        "Signal<bool>",
        "false",
        "Reported to assistive technology. The group's invalid prop draws the error style."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the field element."
    ),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes. There is no label prop, so name the field with a11y:label."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves from the field to each button in the group.",
    },
    KeyDoc {
        keys: &["Enter", "Space"],
        action: "Presses the focused InputGroupButton.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "In InputGroupTextarea, inserts a line break.",
    },
];

#[component]
fn Page() -> impl IntoView {
    crate::pages::preview::install();
    view! {
        DocPage(
            title = "Input Group",
            lead = "A text field with icons, text and buttons inside its frame.",
            trail = vec!["Components", "Forms"],
            crates = vec!["zgui-ui::input_group"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { InputGroupDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
            }
            Section(title = "Examples") {
                Example(title = "Icons", description = "Icons at the start or end. Give meaningful icons, like the check mark, a label.", files = sources!["examples/icons.rs"]) {
                    box(class = "b-preview") { InputGroupIcons() }
                }
                Example(title = "Text", description = "Prefixes, suffixes and units with `InputGroupText`.", files = sources!["examples/text.rs"]) {
                    box(class = "b-preview") { InputGroupTexts() }
                }
                Example(title = "Buttons", description = "`InputGroupButton` is a `Button` sized to fit inside the frame.", files = sources!["examples/buttons.rs"]) {
                    box(class = "b-preview") { InputGroupButtons() }
                }
                Example(title = "Keyboard shortcut", description = "A `Kbd` hint at the end.", files = sources!["examples/kbd.rs"]) {
                    box(class = "b-preview") { InputGroupKbd() }
                }
                Example(title = "Loading", description = "A spinner while an async check runs. Try **admin**, **ada** or **zgui** for a taken name.", files = sources!["examples/spinner.rs"]) {
                    box(class = "b-preview") { InputGroupSpinner() }
                }
                Example(title = "Textarea with a toolbar", description = "A chat composer: `InputGroupTextarea` with a `BlockEnd` toolbar.", files = sources!["examples/textarea.rs", "examples/textarea.css"]) {
                    InputGroupComposer()
                }
                Example(title = "Block start", description = "A `BlockStart` addon adds a header row above the field.", files = sources!["examples/block_start.rs", "examples/block_start.css"]) {
                    box(class = "b-preview b-preview--md") { InputGroupBlockStart() }
                }
                Example(title = "Disabled and invalid", description = "Set the state on both the group and the field.", files = sources!["examples/states.rs"]) {
                    box(class = "b-preview") { InputGroupStates() }
                }
                Example(title = "Controlled amount", description = "`Binding::controlled` on `InputGroupInput` accepts only digits with up to two decimal places.", files = sources!["examples/controlled.rs", "examples/controlled.css"]) {
                    box(class = "b-preview") { InputGroupControlled() }
                }
            }
            Section(title = "API reference") {
                PropsTable(props = GROUP_PROPS, caption = "InputGroup")
                PropsTable(props = ADDON_PROPS, caption = "InputGroupAddon")
                PropsTable(props = TEXT_PROPS, caption = "InputGroupText")
                PropsTable(props = BUTTON_PROPS, caption = "InputGroupButton")
                PropsTable(props = FIELD_PROPS, caption = "InputGroupInput · InputGroupTextarea")
                Callout(kind = CalloutKind::Note, title = "Imports") {
                    Prose(text = "`InputGroupButtonSize` is not in the prelude. Import it from `zgui_ui::input_group::InputGroupButtonSize`.")
                }
            }
            Section(title = "Keyboard") {
                Prose(text = "The field uses the same editing keys as Input and Textarea.")
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Accessibility") {
                    Prose(text = "The group is announced as a group and addons are decorative. Name the field and each icon-only `InputGroupButton` with `a11y:label`. Give an icon a `label` only when it adds information.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    InputGroup {
        InputGroupAddon { Lucide(icon = lucide::SEARCH) }
        InputGroupInput(placeholder = "Search…", a11y:label = "Search")
        InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
            InputGroupText {"12 results"}
        }
    }
}"#;
