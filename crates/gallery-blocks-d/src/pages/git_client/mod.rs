//! The Git Client block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::git_client::GitClientProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/git_client.rs",
    "block/repo.rs",
    "block/history.rs",
    "block/refs.rs",
    "block/staging.rs",
    "block/committing.rs",
    "block/remote.rs",
    "block/ops.rs",
    "block/keys.rs",
    "block/toolbar.rs",
    "block/branch_switcher.rs",
    "block/remote_button.rs",
    "block/new_branch.rs",
    "block/sidebar.rs",
    "block/side_group.rs",
    "block/side_item.rs",
    "block/stash_item.rs",
    "block/history_view.rs",
    "block/commit_list.rs",
    "block/commit_row.rs",
    "block/graph_cell.rs",
    "block/ref_pill.rs",
    "block/author_avatar.rs",
    "block/commit_details.rs",
    "block/commit_meta.rs",
    "block/changed_files.rs",
    "block/changed_file.rs",
    "block/status_letter.rs",
    "block/changes_view.rs",
    "block/staging_lists.rs",
    "block/staging_row.rs",
    "block/staging_entry.rs",
    "block/composer.rs",
    "block/message_box.rs",
    "block/diff_view.rs",
    "block/diff_header.rs",
    "block/diff_panes.rs",
    "block/hunk_block.rs",
    "block/hunk_editor.rs",
    "block/diff_docs.rs",
    "block/status_bar.rs",
    "block/graph.rs",
    "block/commit.rs",
    "block/diff.rs",
    "block/time.rs",
    "block/data.rs",
    "block/log_0_4.rs",
    "block/log_0_3.rs",
    "block/worktree.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Git Client",
            lead = "A Git client with a commit graph, staging lists, hunk-by-hunk staging in a \
                    diff view, a commit composer with 50/72 guides, and fetch, pull and push.",
            trail = vec!["Blocks", "Developer"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                GitClient()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "combobox") {"Combobox"}
                    PageLink(to = "virtual-list") {"Virtual List"}
                    PageLink(to = "resizable") {"Resizable"}
                    PageLink(to = "collapsible") {"Collapsible"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "checkbox") {"Checkbox"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "avatar") {"Avatar"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "spinner") {"Spinner"}
                    PageLink(to = "empty") {"Empty"}
                    PageLink(to = "toast") {"Toast"}
                    PageLink(to = "ecosystem/editor") {"zgui-editor"}
                }
                Prose(text = "Diffs and the commit message are read-only zgui-editor views, with added \
                    and removed lines drawn as decorations. The commit graph is drawn on one \
                    `canvas` per lane colour, taken from the theme's chart palette.")
            }
        }
    }
}
