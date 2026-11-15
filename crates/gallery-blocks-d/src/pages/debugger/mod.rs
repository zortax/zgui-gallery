//! The Debugger block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::debugger::DebuggerProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/debugger.rs",
    "block/session.rs",
    "block/run.rs",
    "block/evaluate.rs",
    "block/keys.rs",
    "block/breakpoints.rs",
    "block/condition.rs",
    "block/watch.rs",
    "block/console.rs",
    "block/vars.rs",
    "block/decorate.rs",
    "block/toolbar.rs",
    "block/debug_controls.rs",
    "block/tool_button.rs",
    "block/side_bar.rs",
    "block/pane_head.rs",
    "block/variables.rs",
    "block/variable_row.rs",
    "block/var_menu.rs",
    "block/watch_list.rs",
    "block/watch_row.rs",
    "block/call_stack.rs",
    "block/frame_row.rs",
    "block/breakpoint_list.rs",
    "block/breakpoint_row.rs",
    "block/follow.rs",
    "block/editor_pane.rs",
    "block/file_tab.rs",
    "block/stop_banner.rs",
    "block/file_editor.rs",
    "block/gutter_menu.rs",
    "block/condition_popover.rs",
    "block/bottom_panel.rs",
    "block/console_view.rs",
    "block/output_view.rs",
    "block/status_bar.rs",
    "block/trace.rs",
    "block/value.rs",
    "block/machine.rs",
    "block/world.rs",
    "block/play.rs",
    "block/play_lexer.rs",
    "block/play_parser.rs",
    "block/play_eval.rs",
    "block/expr_parse.rs",
    "block/expr_eval.rs",
    "block/sources.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Debugger",
            lead = "A debugger paused in a small Rust program, with stepping, conditional \
                    breakpoints, a variables tree, watches, a call stack and a debug console.",
            trail = vec!["Blocks", "Developer"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "780px") {
                Debugger()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "ecosystem/editor") {"zgui-editor"}
                    PageLink(to = "resizable") {"Resizable"}
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "checkbox") {"Checkbox"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "kbd") {"Kbd"}
                    PageLink(to = "spinner") {"Spinner"}
                    PageLink(to = "separator") {"Separator"}
                    PageLink(to = "toast") {"Toast"}
                }
                Prose(text = "Each source file is a read-only zgui-editor. Breakpoints and the \
                    current-line arrow are gutter marks, and inline values are end-of-line \
                    notes.")
            }
        }
    }
}
