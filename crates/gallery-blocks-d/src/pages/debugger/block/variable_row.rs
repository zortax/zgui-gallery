use std::collections::HashSet;
use std::sync::Arc;

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::session::Session;
use super::vars::{VAR_ROW, VarRow};

/// One row of the variables tree, placed at its index with a transform.
///
/// A value that changed since the last pause flashes: a background animation and nothing else,
/// so the row keeps its size. The animation's name alternates between two identical keyframes
/// from one pause to the next, which is what restarts it when the same value changes again.
#[component]
pub fn VariableRow(
    session: Session,
    rows: Memo<Vec<VarRow>>,
    changed: Memo<HashSet<String>>,
    path: Arc<str>,
) -> impl IntoView {
    let vars = session.vars;
    let key = path.clone();
    let row = Memo::new(move |_| {
        rows.with(|r| {
            r.iter()
                .enumerate()
                .find(|(_, row)| row.path == key)
                .map(|(i, row)| (i, row.clone()))
        })
    });
    let get = move |f: fn(&VarRow) -> String| {
        row.with(|r| r.as_ref().map(|(_, r)| f(r)).unwrap_or_default())
    };
    let flag = move |f: fn(&VarRow) -> bool| row.with(|r| r.as_ref().is_some_and(|(_, r)| f(r)));
    let place = move || {
        let at = row.with(|r| r.as_ref().map_or(0, |(i, _)| *i));
        Some(format!("translateY({}px)", at as f32 * VAR_ROW))
    };
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let selected = {
        let path = path.clone();
        move || vars.selected.with(|s| s.as_ref() == Some(&path))
    };
    let flash = {
        let path = path.to_string();
        move || {
            let lit = !flag(|r| r.scope) && changed.with(|c| c.contains(&path));
            lit.then(|| {
                if session.moves.get().is_multiple_of(2) {
                    "a"
                } else {
                    "b"
                }
                .to_owned()
            })
        }
    };

    let node = NodeRef::new();
    let named = {
        let selected = selected.clone();
        RenderEffect::new(move |_| vars.mark_row(node, selected()))
    };
    on_cleanup_local(move || {
        drop(named);
        vars.mark_row(node, false);
    });
    let label = move || {
        format!(
            "{} {}",
            get(|r| r.name.to_string()),
            get(|r| r.value.to_string())
        )
    };
    let (select_path, toggle_path) = (path.clone(), path.clone());

    view! {
        row(
            node_ref = node,
            class = "dbg-row dbg-var",
            style:transform = place,
            var:--dbg-depth = move || Some(get(|r| r.depth.to_string())),
            attr:data-scope = move || on(flag(|r| r.scope)),
            attr:data-parent = move || on(flag(|r| r.parent)),
            attr:data-open = move || on(flag(|r| r.open)),
            attr:data-selected = {let selected = selected.clone(); move || on(selected())},
            a11y:role = {Role::TreeItem},
            a11y:label = move || label(),
            a11y:selected = move || selected(),
            a11y:expanded = move || flag(|r| r.open),
            on:pointer_down = move |ev| {
                if matches!(ev.button, Some(PointerButton::Primary | PointerButton::Secondary)) {
                    vars.selected.set(Some(select_path.clone()));
                }
            },
            on:double_click = {let path = path.clone(); move |_| vars.toggle(&path)}
        ) {
            box(
                class = "dbg-var__chevron",
                on:click = move |ev| {
                    vars.toggle(&toggle_path);
                    ev.stop_propagation();
                }
            ) {
                Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm)
            }
            text(class = "dbg-var__name") {{move || get(|r| if r.scope { r.name.to_string() } else { format!("{}:", r.name) })}}
            text(
                class = "dbg-var__value",
                attr:data-tone = move || Some(get(|r| r.tone.name().to_owned())),
                attr:data-flash = flash
            ) {{move || get(|r| r.value.to_string())}}
        }
    }
}
