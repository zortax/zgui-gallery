use zgui::prelude::*;
use zgui::vocab::NodeId;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::actions::Action;
use super::scope_chip::ScopeChipProps;
use super::state::{Mode, Runner};

/// How many lines of emoji Page Up and Page Down move, about what the grid shows.
const PAGE_LINES: usize = 5;

/// The search field, with the chip that says what is being searched before it.
///
/// The caret never leaves the field: the arrows, Tab and Enter act on the list from here, and
/// the selected item is named to a reader as the field's active descendant. In the clipboard
/// history, Alt with the left and right arrows changes the kind of entry shown. The placeholder
/// follows the mode through the custom property the field draws it from.
#[component]
pub fn SearchBar(runner: Runner) -> impl IntoView {
    let query = Binding::controlled(
        Signal::derive_local(move || runner.query.get()),
        move |text: String| runner.type_query(text),
    );
    let active = move || {
        NodeId(
            runner
                .active_node()
                .and_then(|n| n.get())
                .map_or(0, |n| n.as_u64()),
        )
    };
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        let mode = runner.mode.get_untracked();
        let grid = mode == Mode::Emoji;
        let kinds = mode == Mode::Clipboard && ev.modifiers.alt();
        let plain = !ev.modifiers.control() && !ev.modifiers.alt();
        match &ev.key {
            _ if ev.modifiers.control() && runner.run_shortcut(ev) => {}
            Key::Named(NamedKey::ArrowRight) if kinds => runner.step_filter(1),
            Key::Named(NamedKey::ArrowLeft) if kinds => runner.step_filter(-1),
            Key::Named(NamedKey::ArrowDown) if grid => runner.step_line(true, 1),
            Key::Named(NamedKey::ArrowUp) if grid => runner.step_line(false, 1),
            Key::Named(NamedKey::PageDown) if grid => runner.step_line(true, PAGE_LINES),
            Key::Named(NamedKey::PageUp) if grid => runner.step_line(false, PAGE_LINES),
            Key::Named(NamedKey::ArrowRight) if grid => runner.step(1),
            Key::Named(NamedKey::ArrowLeft) if grid => runner.step(-1),
            Key::Named(NamedKey::ArrowDown) => runner.step(1),
            Key::Named(NamedKey::ArrowUp) => runner.step(-1),
            Key::Named(NamedKey::PageDown) => runner.step(8),
            Key::Named(NamedKey::PageUp) => runner.step(-8),
            Key::Named(NamedKey::Tab) => runner.step_section(!ev.modifiers.shift()),
            Key::Named(NamedKey::Enter) if plain => runner.run(Action::Primary),
            Key::Named(NamedKey::Backspace) if runner.backspace_empty() => {}
            _ => return,
        }
        ev.prevent_default();
        ev.stop_propagation();
    };
    let placeholder = move || Some(format!("\"{}\"", runner.mode.get().placeholder()));

    view! {
        row(class = "launcher-search") {
            ScopeChip(runner = runner)
            Input(
                value = query,
                node_ref = runner.field,
                label = "Search",
                class = "launcher-search__field",
                var:--zui-field-placeholder = placeholder,
                a11y:active_descendant = active,
                on:key_down = on_key
            )
        }
    }
}
