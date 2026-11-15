use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::keymap::Keymap;
use super::search_field::SearchFieldProps;

/// The search, the modifier filter, the user-only switch and the count. The count has a slot
/// as wide as its longest form, so a filter that changes it moves nothing.
#[component]
pub fn Toolbar(keymap: Keymap) -> impl IntoView {
    let user_label = NodeRef::new();
    let user_switch = NodeRef::new();
    let count = move || match keymap.counts() {
        (shown, all, true) => format!("{shown} of {all} bindings"),
        (_, all, false) => format!("{all} bindings"),
    };

    view! {
        row(class = "keymap-toolbar") {
            SearchField(keymap = keymap)
            // Exactly these modifiers: Ctrl alone lists Ctrl+S but not Ctrl+Shift+S. The drawn
            // keyboard shows the same layer.
            ToggleGroup(
                selection = ToggleSelection::Multiple,
                value = keymap.mod_filter,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                label = "Modifiers",
                class = "keymap-toolbar__mods"
            ) {
                ToggleGroupItem(value = "ctrl") {"Ctrl"}
                ToggleGroupItem(value = "shift") {"Shift"}
                ToggleGroupItem(value = "alt") {"Alt"}
                ToggleGroupItem(value = "super") {"Super"}
            }
            row(class = "keymap-toolbar__user") {
                Switch(
                    node_ref = user_switch,
                    checked = keymap.user_only,
                    size = SwitchSize::Sm,
                    labelled_by = user_label
                )
                Label(node_ref = user_label, control = user_switch) {"User only"}
            }
            spacer()
            text(class = "keymap-count", a11y:live = zgui::vocab::Live::Polite) {{count}}
        }
    }
}
