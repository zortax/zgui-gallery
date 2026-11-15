use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::kb::Kb;
use super::tool_button::ToolButtonProps;
use super::vault_tree::VaultTreeProps;

/// The left sidebar: the vault's name and its actions, a field that opens the quick switcher,
/// and the tree of folders and notes.
#[component]
pub fn VaultPane(kb: Kb) -> impl IntoView {
    view! {
        column(class = "kb-vault") {
            row(class = "kb-vault__head") {
                text(class = "kb-vault__name") {"Workshop"}
                ToolButton(icon = lucide::SQUARE_PEN, label = "New note", keys = "Ctrl+N", on_press = move || kb.new_note())
                ToolButton(icon = lucide::FOLDER_PLUS, label = "New folder", on_press = move || kb.new_folder())
                ToolButton(
                    icon = lucide::CHEVRONS_DOWN_UP,
                    label = "Collapse all",
                    disabled = Signal::derive_local(move || kb.expanded.with(Vec::is_empty)),
                    on_press = move || kb.collapse_all()
                )
            }
            control(
                class = "kb-search",
                tabindex = Focus::Sequential,
                a11y:role = {Role::Button},
                a11y:label = "Search notes",
                on:click = move |_| kb.open_switcher("")
            ) {
                Lucide(icon = lucide::SEARCH, size = IconSize::Sm)
                text(class = "kb-search__text") {"Search notes"}
                Kbd(class = "kb-search__keys") {"Ctrl P"}
            }
            VaultTree(kb = kb)
        }
    }
}
