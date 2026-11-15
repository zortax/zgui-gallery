//! The Toggle Group page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::controlled::ToggleGroupControlledProps;
use examples::demo::ToggleGroupDemoProps;
use examples::disabled::ToggleGroupDisabledProps;
use examples::single::ToggleGroupSingleProps;
use examples::sizes::ToggleGroupSizesProps;
use examples::spacing::ToggleGroupSpacingProps;
use examples::variants::ToggleGroupVariantsProps;
use examples::vertical::ToggleGroupVerticalProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const GROUP: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<Vec<String>>",
        "Unbound",
        "The selected values when controlled. Pass an RwSignal, or Binding::controlled(read, write)."
    ),
    prop!(
        "default_value",
        "Option<Vec<String>>",
        "None",
        "The initial values when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<Vec<String>>>",
        "None",
        "Called when the selection changes."
    ),
    prop!(
        "selection",
        "ToggleSelection",
        "Single",
        "Single (at most one item on) or Multiple."
    ),
    prop!(
        "variant",
        "ToggleVariant",
        "Default",
        "Default or Outline. Applies to all items."
    ),
    prop!(
        "size",
        "ToggleSize",
        "Md",
        "Sm, Md or Lg. Applies to all items."
    ),
    prop!(
        "spacing",
        "f32",
        "0.0",
        "The gap between items, in spacing steps. 0 joins them."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the group."
    ),
    prop!(
        "orientation",
        "Orientation",
        "Horizontal",
        "Horizontal or Vertical. Sets the layout and the arrow keys."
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
        "Classes merged after the group's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!("children", "Children", "—", "ToggleGroupItems."),
];

const ITEM: &[PropDoc] = &[
    prop!(
        "value",
        "String",
        "—",
        "The item's value."
    ),
    prop!(
        "variant",
        "Option<ToggleVariant>",
        "None",
        "Overrides the group's variant."
    ),
    prop!(
        "size",
        "Option<ToggleSize>",
        "None",
        "Overrides the group's size."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the item."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name, for icon-only items."
    ),
    prop!(
        "node_ref",
        "Option<NodeRef>",
        "None",
        "Binds the item element."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the item's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!("children", "Children", "—", "An icon, a word, or both."),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus into and out of the group. The group is one tab stop.",
    },
    KeyDoc {
        keys: &["ArrowRight", "ArrowDown"],
        action: "Moves focus to the next item.",
    },
    KeyDoc {
        keys: &["ArrowLeft", "ArrowUp"],
        action: "Moves focus to the previous item.",
    },
    KeyDoc {
        keys: &["Home"],
        action: "Moves focus to the first item.",
    },
    KeyDoc {
        keys: &["End"],
        action: "Moves focus to the last item.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "Turns the focused item on or off.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Turns the focused item on or off.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Toggle Group",
            lead = "A set of two-state buttons that can be toggled on or off.",
            trail = vec!["Components", "Actions"],
            crates = vec!["zgui-ui::toggle_group"]
        ) {
            Example(files = sources!["examples/demo.rs"]) { ToggleGroupDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "The value is a `Vec<String>` of the selected items in both selection modes.")
            }
            Section(title = "Examples") {
                Example(title = "Single selection", description = "At most one item on. Press it again to turn it off.", files = sources!["examples/single.rs", "examples/single.css"]) {
                    ToggleGroupSingle()
                }
                Example(title = "Variants", description = "Default and Outline.", files = sources!["examples/variants.rs"]) {
                    ToggleGroupVariants()
                }
                Example(title = "Sizes", description = "Sm, Md and Lg.", files = sources!["examples/sizes.rs"]) {
                    ToggleGroupSizes()
                }
                Example(title = "Spacing", description = "Separate items with `spacing` above zero.", files = sources!["examples/spacing.rs"]) {
                    ToggleGroupSpacing()
                }
                Example(title = "Vertical", description = "A vertical tool palette.", files = sources!["examples/vertical.rs"]) {
                    ToggleGroupVertical()
                }
                Example(title = "Disabled", description = "A disabled item and a disabled group.", files = sources!["examples/disabled.rs"]) {
                    ToggleGroupDisabled()
                }
                Example(title = "Controlled", description = "A controlled value that always keeps one day selected.", files = sources!["examples/controlled.rs", "examples/controlled.css"]) {
                    ToggleGroupControlled()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = GROUP, caption = "ToggleGroup")
                PropsTable(props = ITEM, caption = "ToggleGroupItem")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Accessibility") {
                Prose(text = "The group is a toolbar named by `label`. Items are announced as radio buttons in single selection and as toggle buttons in multiple selection.")
                Callout(kind = CalloutKind::Tip, title = "Toggle Group or Button Group?") {
                    Prose(text = "Use a Button Group for related actions that have no on/off state.")
                    row(class = "doc-row") { PageLink(to = "button-group") {"Button Group"} }
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

let align = RwSignal::new_local(vec!["left".to_owned()]);

view! {
    ToggleGroup(value = align, label = "Alignment") {
        ToggleGroupItem(value = "left", label = "Left") { Lucide(icon = lucide::TEXT_ALIGN_START) }
        ToggleGroupItem(value = "center", label = "Centre") { Lucide(icon = lucide::TEXT_ALIGN_CENTER) }
    }
}"#;
