use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::session::Session;
use super::vars::VarRow;

/// The expression that reads the value at `path`: `env.vars["qty"]`, `tokens[2]`, `EVALS`.
pub fn expression(path: &str) -> Option<String> {
    let mut parts = path.split('/');
    let scope = parts.next()?;
    let first = parts.next()?;
    let mut out = if scope == "statics" {
        first.rsplit("::").next().unwrap_or(first).to_owned()
    } else {
        first.to_owned()
    };
    for part in parts {
        if part.starts_with('[') {
            out.push_str(part);
        } else {
            out.push('.');
            out.push_str(part);
        }
    }
    Some(out)
}

/// The context menu of the variables tree. A secondary press selects its row first, so the
/// menu acts on the selected row.
#[component]
pub fn VarMenu(session: Session, rows: Memo<Vec<VarRow>>) -> impl IntoView {
    let toasts = use_toaster();
    let clipboard = try_use_clipboard();
    let selected = move || {
        let path = session.vars.selected.get_untracked()?;
        rows.with_untracked(|r| r.iter().find(|row| row.path == path).cloned())
            .filter(|row| !row.scope)
    };
    let none = Signal::derive_local(move || {
        session
            .vars
            .selected
            .with(|s| s.as_ref().is_none_or(|p| !p.contains('/')))
    });
    let copy = move |text: String, what: &'static str| {
        if let Some(clipboard) = &clipboard {
            clipboard.set_text(ClipboardKind::Standard, text);
        }
        if let Some(toasts) = toasts {
            toasts.push(Toast::new(what).kind(ToastKind::Success));
        }
    };
    let copy_value = {
        let copy = copy.clone();
        UnsyncCallback::new(move |()| {
            if let Some(row) = selected() {
                copy(row.value.to_string(), "Value copied");
            }
        })
    };
    let copy_expr = UnsyncCallback::new(move |()| {
        if let Some(expr) = selected().and_then(|row| expression(&row.path)) {
            copy(expr, "Expression copied");
        }
    });
    let watch = UnsyncCallback::new(move |()| {
        if let Some(expr) = selected().and_then(|row| expression(&row.path)) {
            session.watch.add_expr(&expr);
        }
    });

    view! {
        MenuItem(on_select = copy_value, disabled = none) {
            Lucide(icon = lucide::COPY)
            "Copy Value"
        }
        MenuItem(on_select = copy_expr, disabled = none) {
            Lucide(icon = lucide::BRACES)
            "Copy as Expression"
        }
        MenuSeparator()
        MenuItem(on_select = watch, disabled = none) {
            Lucide(icon = lucide::EYE)
            "Add to Watch"
        }
    }
}
