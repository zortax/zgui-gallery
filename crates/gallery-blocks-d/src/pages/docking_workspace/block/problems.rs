use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_editor::{Command, Motion, ScrollCmd};

use super::data::{Level, PROBLEMS, Problem, problems};
use super::panel::PanelId;
use super::panel_bar::PanelBarProps;
use super::workspace::Workspace;

/// The build's diagnostics. A problem in `menu.rs` opens the script at its line; one in the
/// scene opens the scene.
#[component]
pub fn Problems(ws: Workspace) -> impl IntoView {
    let summary = format!(
        "{} error · {} warnings · {} info",
        problems(Level::Error),
        problems(Level::Warn),
        problems(Level::Info)
    );
    let rows = PROBLEMS
        .iter()
        .map(|problem| view! { ProblemRow(ws = ws, problem = problem) }.into_view())
        .collect::<Vec<_>>();

    view! {
        column(class = "dockw-pane") {
            PanelBar(title = summary)
            column(class = "dockw-problems", a11y:role = {Role::List}) {{rows}}
        }
    }
}

#[component]
fn ProblemRow(ws: Workspace, problem: &'static Problem) -> impl IntoView {
    let (dock, studio) = (ws.dock, ws.studio);
    let icon = match problem.level {
        Level::Error => lucide::CIRCLE_X,
        Level::Warn => lucide::TRIANGLE_ALERT,
        _ => lucide::INFO,
    };
    let place = if problem.line > 0 {
        format!("{}:{}:{}", problem.file, problem.line, problem.col)
    } else {
        problem.file.to_owned()
    };
    let open = move |_: &mut EventCx<'_, events::Click>| {
        if problem.file.ends_with("menu.rs") {
            dock.show(PanelId::Script);
            if let Some(editor) = studio.editor.get_value() {
                let byte = studio.script.with_value(|d| {
                    let rope = d.rope();
                    rope.line_to_byte((problem.line - 1).min(rope.len_lines() - 1)) + problem.col
                        - 1
                });
                editor.commands([
                    Command::Move {
                        motion: Motion::To(byte),
                        count: 1,
                        extend: false,
                    },
                    Command::Scroll(ScrollCmd::CursorCenter),
                ]);
                editor.focus();
            }
        } else if problem.file.ends_with(".scene") {
            dock.show(PanelId::Scene);
        } else {
            dock.show(PanelId::Explorer);
        }
    };

    view! {
        control(class = "dockw-problem", tabindex = Focus::Sequential, a11y:role = {Role::ListItem}, a11y:label = problem.message, attr:data-level = problem.level.key(), on:click = open) {
            Lucide(icon = icon, size = IconSize::Sm, class = "dockw-problem__icon")
            text(class = "dockw-problem__text") {{problem.message}}
            text(class = "dockw-problem__place") {{place}}
        }
    }
}
