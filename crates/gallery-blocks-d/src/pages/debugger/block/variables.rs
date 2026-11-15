use std::collections::HashSet;
use std::sync::Arc;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::vocab::NodeId;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::follow::keep_row_in_view;
use super::pane_head::PaneHeadProps;
use super::session::Session;
use super::var_menu::VarMenuProps;
use super::variable_row::VariableRowProps;
use super::vars::{VAR_ROW, VarRow};

/// Moves the selection through the shown rows, or opens and closes the selected one.
fn key(session: Session, rows: Memo<Vec<VarRow>>, key: &Key) -> bool {
    let vars = session.vars;
    let selected = vars.selected.get_untracked();
    let (at, row) = rows.with_untracked(|r| {
        let at = selected
            .as_ref()
            .and_then(|s| r.iter().position(|row| &row.path == s));
        (at, at.map(|i| r[i].clone()))
    });
    let len = rows.with_untracked(Vec::len);
    let select = |i: usize| {
        let path = rows.with_untracked(|r| r.get(i).map(|row| row.path.clone()));
        vars.selected.set(path);
    };
    match key {
        Key::Named(NamedKey::ArrowDown) => {
            select(at.map_or(0, |i| (i + 1).min(len.saturating_sub(1))))
        }
        Key::Named(NamedKey::ArrowUp) => select(at.map_or(0, |i| i.saturating_sub(1))),
        Key::Named(NamedKey::Home) => select(0),
        Key::Named(NamedKey::End) => select(len.saturating_sub(1)),
        Key::Named(NamedKey::ArrowRight) => match row {
            Some(row) if row.parent && !row.open => vars.set_open(&row.path, true),
            Some(row) if row.open => select(at.unwrap_or(0) + 1),
            _ => {}
        },
        Key::Named(NamedKey::ArrowLeft) => match row {
            Some(row) if row.open => vars.set_open(&row.path, false),
            Some(row) => {
                let parent = row.path.rsplit_once('/').map(|(p, _)| Arc::<str>::from(p));
                if parent.is_some() {
                    vars.selected.set(parent);
                }
            }
            None => {}
        },
        Key::Named(NamedKey::Enter) | Key::Named(NamedKey::Space) => match row {
            Some(row) if row.parent => vars.toggle(&row.path),
            _ => return false,
        },
        _ => return false,
    }
    true
}

/// The Variables section: the selected frame's locals and the statics, as one tree.
///
/// The tree is one tab stop that names its selected row as the active descendant. Every row
/// has a fixed height and is placed at `index × height`, keyed by its path, so opening a value
/// slides the rows below it down, and a step that brings a local into scope slides the rest.
/// While the program runs, the last paused values dim; with no program, an empty state shows
/// in the same box.
#[component]
pub fn Variables(session: Session) -> impl IntoView {
    let vars = session.vars;
    let rows = Memo::new(move |_| session.var_rows());
    let changed: Memo<HashSet<String>> = Memo::new(move |_| session.changed());
    let height = move || Some(format!("{}px", rows.with(Vec::len) as f32 * VAR_ROW));
    let active = move || {
        NodeId(
            vars.current
                .get()
                .and_then(|n| n.get())
                .map_or(0, |n| n.as_u64()),
        )
    };
    let on = |yes: bool| yes.then(|| "true".to_owned());
    // A row the keys select is scrolled into view.
    let follow = RenderEffect::new(move |_| {
        let Some(path) = vars.selected.get() else {
            return;
        };
        if let Some(at) = rows.with_untracked(|r| r.iter().position(|row| row.path == path)) {
            keep_row_in_view(vars.port, at, VAR_ROW);
        }
    });
    on_cleanup_local(move || drop(follow));

    view! {
        column(class = "dbg-pane dbg-vars", attr:data-running = move || on(session.running())) {
            PaneHead(title = "Variables") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "dbg-vars__collapse",
                    a11y:label = "Collapse all",
                    on:click = move |_| vars.collapse_all()
                ) {
                    Lucide(icon = lucide::CHEVRONS_DOWN_UP)
                }
            }
            box(class = "dbg-pane__body") {
                ContextMenu {
                    ContextMenuTrigger(class = "dbg-pane__area") {
                        box(node_ref = vars.port, class = "dbg-pane__port") {
                            box(
                                class = "dbg-list",
                                tabindex = Focus::Sequential,
                                style:height = height,
                                a11y:role = {Role::Tree},
                                a11y:label = "Variables",
                                a11y:active_descendant = active,
                                on:key_down = move |ev| {
                                    if key(session, rows, &ev.key) {
                                        ev.prevent_default();
                                        ev.stop_propagation();
                                    }
                                }
                            ) {
                                for row in move || rows.get(), key = |row: &VarRow| row.path.clone() {
                                    VariableRow(session = session, rows = rows, changed = changed, path = row.path.clone())
                                }
                            }
                        }
                    }
                    ContextMenuContent(class = "dbg-menu") {
                        VarMenu(session = session, rows = rows)
                    }
                }
                box(class = "dbg-face dbg-pane__empty", attr:data-on = move || on(!session.live())) {
                    Lucide(icon = lucide::CIRCLE_PAUSE)
                    text {"Variables show while the program is paused."}
                }
            }
        }
    }
}
