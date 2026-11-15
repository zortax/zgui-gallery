//! The Accessibility & keyboard page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use crate::parts::RefTableProps;
use examples::focus_order::FocusOrderProps;
use examples::focus_trap::FocusTrapPanelProps;
use examples::keyboard::KeyboardGridProps;
use examples::labels::LabelsAndRelationsProps;
use examples::roving::RovingToolbarProps;
use examples::switch::AccessibleSwitchProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Accessibility & keyboard",
            lead = "Roles, names, focus and keyboard handling for controls you build yourself.",
            trail = vec!["Getting started"],
            crates = vec!["zgui::a11y", "zgui::vocab::Role", "zgui-ui-primitives::focus"]
        ) {
            Callout(kind = CalloutKind::Tip, title = "zgui-ui components") {
                Prose(text = "zgui-ui components already handle roles, states, keyboard and \
                              focus. You still need to label icon-only buttons with \
                              `a11y:label`.")
            }
            Section(title = "Roles, names and state") {
                Prose(text = "`a11y:role` sets what an element is. Elements without a role are \
                              generic containers, which suits layout boxes. The name comes from \
                              `a11y:label`, then `a11y:labelled_by`, then the element's own text \
                              children.")
                Prose(text = "`state:` attributes are for CSS and `a11y:` attributes are for \
                              assistive technology. A toggle needs both `state:checked` and \
                              `a11y:toggled_on`.")
                Example(
                    title = "A switch from plain elements",
                    description = "Tab to a switch and press Space. One `on:click` handles \
                                   pointer and keyboard.",
                    files = sources!["examples/switch.rs", "examples/switch.css"]
                ) {
                    AccessibleSwitch()
                }
                RefTable(
                    columns = "minmax(190px, auto) 1fr",
                    head = &["Attribute", "Meaning"],
                    rows = A11Y_ATTRS,
                    label = "Common a11y attributes"
                )
            }
            Section(title = "Labels and relations") {
                Prose(text = "Relations such as `a11y:labelled_by`, `a11y:described_by`, \
                              `a11y:controls` and `a11y:error_message` take a `NodeRef`, or a \
                              closure returning `Option<NodeRef>` if the target changes. \
                              zgui-ui's `Label(control = …)` labels a control and focuses it \
                              when pressed.")
                Example(
                    title = "A described field and named icon buttons",
                    description = "Type fewer than three characters to switch the description \
                                   from the hint to the error.",
                    files = sources!["examples/labels.rs", "examples/labels.css"]
                ) {
                    LabelsAndRelations()
                }
            }
            Section(title = "Focus order") {
                Prose(text = "`control`, `field` and `editor` are focusable by default. Other \
                              elements join the Tab order with `tabindex = Focus::Sequential`, \
                              or become focusable only by code or a press with \
                              `Focus::Programmatic`. Tab follows document order.")
                Prose(text = "`NodeRef::focus()` moves focus from code. `focused_node()` is a \
                              signal of the focused element.")
                Example(
                    title = "Sequential and programmatic",
                    description = "Tab through the cards, then remove the middle one from the \
                                   Tab order. Pressing it still focuses it.",
                    files = sources!["examples/focus_order.rs", "examples/focus_order.css"]
                ) {
                    FocusOrder()
                }
                Callout(kind = CalloutKind::Note, title = "The focus ring") {
                    Prose(text = "`:focus-visible` matches keyboard and programmatic focus, \
                                  but not focus from a press. The default ring uses \
                                  `--zgui-ring`. If you remove it, add your own.")
                }
            }
            Section(
                title = "Focus traps",
                description = "Keep Tab inside modal surfaces."
            ) {
                Prose(text = "`FocusScope` from zgui-ui-primitives keeps Tab inside its subtree \
                              while `trapped` is true. `FocusTrapOptions::MODAL` also moves focus \
                              in and restores it on release; `CONFINE_ONLY` only confines.")
                Prose(text = "The lower-level `NodeRef::trap_focus(options)` returns a guard. \
                              The trap ends when the guard is dropped.")
                Example(
                    title = "Trap and release",
                    description = "Trap focus and press Tab to cycle inside the panel. Escape \
                                   or Release returns focus to the button.",
                    files = sources!["examples/focus_trap.rs", "examples/focus_trap.css"]
                ) {
                    FocusTrapPanel()
                }
            }
            Section(title = "Keyboard handling") {
                Prose(text = "Key events go to the focused element and bubble up, so a listener \
                              on a container receives keys for its children.")
                Prose(text = "Match `key` for the key's meaning \
                              (`Key::Named(NamedKey::Escape)`), `key_without_modifiers` for \
                              shortcuts and `physical` for key positions. Use \
                              `key.inserted_text()` for text input. Call `prevent_default()` on \
                              keys you handle, and ignore `repeat` for one-shot commands.")
                Example(
                    title = "Arrow keys on a board",
                    description = "Click the board, then move the marker with the arrow keys.",
                    files = sources!["examples/keyboard.rs", "examples/keyboard.css"]
                ) {
                    KeyboardGrid()
                }
                CodeBlock(code = SHORTCUT, lang = Lang::Rust, title = "A shortcut on a container")
            }
            Section(
                title = "Composite widgets",
                description = "One Tab stop for the group, arrow keys inside it."
            ) {
                Prose(text = "Toolbars, tab lists, menus and radio groups take one Tab stop; \
                              arrow keys move between items. `RovingFocus` makes one item \
                              `Focus::Sequential` and the rest `Focus::Programmatic`. Each item \
                              calls `use_roving_item(node)`.")
                Example(
                    title = "A roving toolbar",
                    description = "Tab to the toolbar and use the arrow keys.",
                    files = sources!["examples/roving.rs", "examples/roving.css"]
                ) {
                    RovingToolbar()
                }
            }
            Section(title = "Announcing changes") {
                Prose(text = "Text changes in a live region are read out. `Live::Polite` waits \
                              for a pause; `Live::Assertive` interrupts and is for urgent \
                              messages. `Role::Alert` and `Role::Status` are live by default.")
                CodeBlock(code = LIVE, lang = Lang::Rust)
            }
            Section(
                title = "Built-in keys",
                description = "Handled by the framework."
            ) {
                KeyboardTable(keys = KEYS)
            }
        }
    }
}

const A11Y_ATTRS: &[&[&str]] = &[
    &[
        "a11y:role",
        "What the element is: `Role::Button`, `Switch`, `Slider`, `Dialog`, \
        `Heading`, `Toolbar`…",
    ],
    &[
        "a11y:label",
        "The name, when there is no visible text (e.g. an icon-only button).",
    ],
    &["a11y:labelled_by", "The element whose text names this one."],
    &[
        "a11y:described_by",
        "The element whose text describes this one, such as a hint or error.",
    ],
    &[
        "a11y:toggled_on",
        "On or off, for switches and toggle buttons only.",
    ],
    &[
        "a11y:expanded",
        "Whether the controlled content is shown.",
    ],
    &[
        "a11y:disabled",
        "Announced as unavailable. Pair with `state:disabled`, which removes the \
        element from the focus order.",
    ],
    &[
        "a11y:live",
        "`Live::Polite` or `Live::Assertive`. Text changes are read out.",
    ],
];

const SHORTCUT: &str = r#"column(class = "editor-pane", on:key_down = move |ev| {
    // Ctrl+K on Linux and Windows, Cmd+K on macOS; a held key repeats, a command should not.
    if !ev.repeat && ev.modifiers.primary() && ev.key_without_modifiers.as_str() == Some("k") {
        ev.prevent_default();
        palette.set(true);
    }
    // A plain Delete must not steal the key from a focused text field.
    if ev.key == Key::Named(NamedKey::Delete) && !focus_is_text_entry() {
        remove_selected();
    }
}) {
    // …
}"#;

const LIVE: &str = r#"use zgui::vocab::Live;

view! {
    text(class = "cart__count", a11y:live = Live::Polite) {
        {move || format!("{} items in your cart", items.get().len())}
    }
}"#;

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves focus to the next element, staying inside an active \
        focus trap.",
    },
    KeyDoc {
        keys: &["Shift+Tab"],
        action: "Moves focus to the previous element.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Clicks the focused element.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "Clicks the focused element.",
    },
    KeyDoc {
        keys: &["Ctrl+A", "Ctrl+C", "Ctrl+V"],
        action: "Select all, copy and paste in a \
        field or editor (Cmd on macOS).",
    },
    KeyDoc {
        keys: &["Ctrl+Z", "Ctrl+Shift+Z"],
        action: "Undo and redo in a field or editor.",
    },
];
