//! The Command page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::demo::CommandDemoProps;
use examples::dialog::CommandDialogDemoProps;
use examples::empty::CommandEmptyStateProps;
use examples::selection::CommandSelectionProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const ROOT: &[PropDoc] = &[
    prop!(
        "value",
        "Binding<String>",
        "Unbound",
        "The chosen command's value, when controlled."
    ),
    prop!(
        "default_value",
        "Option<String>",
        "None",
        "The initial value, when uncontrolled."
    ),
    prop!(
        "on_change",
        "Option<UnsyncCallback<String>>",
        "None",
        "Called with each chosen command's value."
    ),
    prop!(
        "class / attrs",
        "Classes / Attrs",
        "—",
        "Merged onto the palette (.zui-command)."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "A CommandInput and a CommandList."
    ),
];

const INPUT: &[PropDoc] = &[
    prop!(
        "placeholder",
        "Option<String>",
        "None",
        "Shown while the field is empty."
    ),
    prop!(
        "label",
        "String",
        "\"Search\"",
        "The field's accessible name."
    ),
    prop!(
        "labelled_by",
        "Option<NodeRef>",
        "None",
        "An element whose text names the field instead."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Disables the field."
    ),
    prop!(
        "class / attrs",
        "Classes / Attrs",
        "—",
        "Merged onto the text field."
    ),
];

const LIST: &[PropDoc] = &[
    prop!(
        "CommandList · label",
        "Option<String>",
        "None",
        "The list's accessible name. It scrolls past 300 px."
    ),
    prop!(
        "CommandGroup · label",
        "Option<String>",
        "None",
        "A visible heading and the group's accessible name."
    ),
    prop!(
        "CommandSeparator",
        "class, attrs",
        "—",
        "A rule between groups."
    ),
    prop!(
        "CommandShortcut",
        "Children",
        "—",
        "A keystroke drawn at the end of an item. It does not bind the key."
    ),
    prop!(
        "CommandEmpty",
        "ChildrenFn",
        "—",
        "Shown when no item matches. Announced politely."
    ),
];

const ITEM: &[PropDoc] = &[
    prop!(
        "value",
        "impl Into<String>",
        "—",
        "Reported to the Command's value and on_change when chosen."
    ),
    prop!(
        "text",
        "Option<String>",
        "value",
        "The text the filter matches. Add keywords here."
    ),
    prop!(
        "disabled",
        "Signal<bool>",
        "false",
        "Shown but skipped by the arrows and Enter."
    ),
    prop!(
        "on_select",
        "Option<UnsyncCallback<()>>",
        "None",
        "Called when the item is chosen with Enter or a click."
    ),
    prop!(
        "class / attrs",
        "Classes / Attrs",
        "—",
        "Merged onto the option."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "An icon, the label and an optional CommandShortcut. Unmounted while filtered out."
    ),
];

const DIALOG: &[PropDoc] = &[
    prop!(
        "open",
        "Binding<bool>",
        "Unbound",
        "Whether the palette dialog is open."
    ),
    prop!("default_open", "bool", "false", "Whether it starts open."),
    prop!(
        "on_open_change",
        "Option<UnsyncCallback<bool>>",
        "None",
        "Called when it opens or closes on its own."
    ),
    prop!(
        "title",
        "String",
        "\"Commands\"",
        "The dialog's accessible name. Not displayed."
    ),
    prop!(
        "dismiss_control",
        "bool",
        "true",
        "Whether to show the close button in the corner."
    ),
    prop!(
        "class / attrs",
        "Classes / Attrs",
        "—",
        "Merged onto the palette inside the dialog."
    ),
    prop!(
        "children",
        "ChildrenFn",
        "—",
        "A CommandInput and a CommandList, rebuilt on every open."
    ),
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["A–Z"],
        action: "Filters the list.",
    },
    KeyDoc {
        keys: &["↓", "↑"],
        action: "Moves the highlight through matching items, skipping disabled ones.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "First or last command.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Runs the highlighted command.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "In a CommandDialog, closes it and returns focus to what opened it.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Command",
            lead = "A command menu with a search field and a filtered list.",
            trail = vec!["Components", "Menus"],
            crates = vec!["zgui-ui::command"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/command.css"]) { CommandDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "The list renders inline, or inside a `CommandDialog`. Filtering is a case-insensitive substring match on each item's `text`.")
            }
            Section(title = "Examples") {
                Example(title = "Dialog", description = "A `CommandDialog` opened by a button or Ctrl+J. Running a command closes it.", files = sources!["examples/dialog.rs"]) {
                    CommandDialogDemo()
                }
                Example(title = "Value and on_change", description = "The chosen value in a signal, with `on_change`.", files = sources!["examples/selection.rs", "examples/command.css"]) {
                    CommandSelection()
                }
                Example(title = "Empty state", description = "A custom `CommandEmpty`. Type a name that is not listed.", files = sources!["examples/empty.rs", "examples/empty.css", "examples/command.css"]) {
                    CommandEmptyState()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ROOT, caption = "Command")
                PropsTable(props = INPUT, caption = "CommandInput")
                PropsTable(props = ITEM, caption = "CommandItem")
                PropsTable(props = LIST, caption = "CommandList · CommandGroup · CommandSeparator · CommandShortcut · CommandEmpty")
                PropsTable(props = DIALOG, caption = "CommandDialog")
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
                Callout(kind = CalloutKind::Note, title = "Focus stays in the field") {
                    Prose(text = "The highlighted item is the field's active descendant, so screen readers follow the arrow keys while focus stays in the field.")
                }
                Callout(kind = CalloutKind::Tip, title = "Global shortcut") {
                    Prose(text = "To open a palette from anywhere, bind the key with a capture listener on the window root, as the dialog example does for Ctrl+J.")
                }
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Command {
        CommandInput(placeholder = "Type a command…", label = "Command")
        CommandList {
            CommandGroup(label = "Invoices") {
                CommandItem(value = "invoice.new", text = "New invoice") {"New invoice"}
                CommandItem(value = "invoice.export", text = "Export invoices") {
                    "Export invoices"
                    CommandShortcut {"Ctrl+E"}
                }
            }
            CommandEmpty {"Nothing by that name."}
        }
    }
}"#;
