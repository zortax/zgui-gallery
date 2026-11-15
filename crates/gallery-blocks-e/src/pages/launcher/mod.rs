//! The Launcher block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::launcher::LauncherProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/launcher.rs",
    "block/state.rs",
    "block/kinds.rs",
    "block/navigation.rs",
    "block/actions.rs",
    "block/run.rs",
    "block/history.rs",
    "block/results.rs",
    "block/clips.rs",
    "block/emoji_layout.rs",
    "block/fuzzy.rs",
    "block/calc.rs",
    "block/units.rs",
    "block/wallpaper.rs",
    "block/top_bar.rs",
    "block/desktop_hint.rs",
    "block/hud.rs",
    "block/window.rs",
    "block/search_bar.rs",
    "block/scope_chip.rs",
    "block/root_panel.rs",
    "block/answer_row.rs",
    "block/result_list.rs",
    "block/heading.rs",
    "block/result_row.rs",
    "block/entry_icon.rs",
    "block/highlighted.rs",
    "block/accessory.rs",
    "block/emoji_panel.rs",
    "block/category_tabs.rs",
    "block/skin_tone_popover.rs",
    "block/emoji_grid.rs",
    "block/emoji_cell.rs",
    "block/emoji.rs",
    "block/clipboard_panel.rs",
    "block/clip_list.rs",
    "block/clip_row.rs",
    "block/clip_icon.rs",
    "block/preview_pane.rs",
    "block/latch.rs",
    "block/entry_head.rs",
    "block/app_preview.rs",
    "block/command_preview.rs",
    "block/file_preview.rs",
    "block/thumbnail.rs",
    "block/link_preview.rs",
    "block/answer_preview.rs",
    "block/emoji_preview.rs",
    "block/clip_preview.rs",
    "block/meta_row.rs",
    "block/footer.rs",
    "block/actions_popover.rs",
    "block/action_list.rs",
    "block/color.rs",
    "block/format.rs",
    "block/data.rs",
    "block/emoji_data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Launcher",
            lead = "A keyboard-driven launcher with fuzzy-matched results, a preview pane, a \
                    calculator, an emoji grid, clipboard history and an actions panel.",
            trail = vec!["Blocks", "System"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "740px") {
                Launcher()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "command") {"Command"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "kbd") {"Kbd"}
                    PageLink(to = "button") {"Button"}
                }
                Prose(text = "Focus stays in the search field. The list is driven from the field's \
                    `on:key_down`, and `active_descendant` points at the selected row (the \
                    combobox pattern).")
            }
        }
    }
}
