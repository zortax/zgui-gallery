//! The IDE block page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::ide::IdeBlockProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "IDE",
            lead = "A file tree, editor tabs, resizable panes, a terminal panel and a status bar.",
            trail = vec!["Ecosystem", "Blocks"],
            crates = vec![
                "zgui-editor",
                "zgui-terminal",
                "zgui-ui::resizable",
                "zgui-ui::collapsible"
            ],
            wide = true
        ) {
            Example(
                files = sources![
                    "examples/ide.rs",
                    "examples/state.rs",
                    "examples/tree.rs",
                    "examples/editor_pane.rs",
                    "examples/panel.rs",
                    "examples/workspace.rs",
                    "examples/ide.css"
                ],
                height = "720px",
                padded = false,
                center = false
            ) {
                IdeBlock()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "ecosystem/editor") {"zgui-editor"}
                    PageLink(to = "ecosystem/terminal") {"zgui-terminal"}
                    PageLink(to = "resizable") {"Resizable"}
                    PageLink(to = "collapsible") {"Collapsible"}
                    PageLink(to = "tabs") {"Tabs"}
                }
                Prose(text = "Each file is one zgui-editor `Document`, so it keeps its edits and \
                              undo history when its tab is closed. The terminal runs a scripted \
                              shell; replace `peer::start(Script::Workspace)` with \
                              `Pty::spawn(...)` to run a real one.")
            }
        }
    }
}
