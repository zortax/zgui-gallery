//! Paragraphs with inline code, and links between pages.

use zgui::prelude::*;
use zgui::{component, view};

use crate::nav::use_nav;

/// One paragraph. Text between backticks is set as inline code, text between double asterisks
/// is set in bold.
///
/// ```ignore
/// Prose(text = "Pass a `RwSignal` to share the value, or use `default_value` for **uncontrolled** state.")
/// ```
#[component]
pub fn Prose(
    /// The paragraph, with `code` and **bold** marks.
    #[prop(into)]
    text: String,
    /// Classes merged after the paragraph's own.
    #[prop(into, optional)]
    class: Classes,
) -> impl IntoView {
    let runs = split_runs(&text)
        .into_iter()
        .map(|(kind, run)| match kind {
            Run::Plain => AnyView::new(view! { text {{run}} }),
            Run::Code => AnyView::new(view! { text(class = "doc-code") {{run}} }),
            Run::Bold => AnyView::new(view! { text(class = "doc-bold") {{run}} }),
        })
        .collect::<Vec<_>>();

    view! {
        box(class = "doc-prose", class = class) {{runs}}
    }
}

/// Inline code outside a [`Prose`] paragraph.
#[component]
pub fn Code(
    /// The code.
    children: Children,
) -> impl IntoView {
    view! { text(class = "doc-code") {{children.into_view_once()}} }
}

/// A link to another gallery page.
#[component]
pub fn PageLink(
    /// The slug of the page.
    to: &'static str,
    /// The link text.
    children: Children,
) -> impl IntoView {
    let nav = use_nav();
    view! {
        control(
            class = "doc-link",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Link},
            on:click = move |_| nav.navigate(to)
        ) {{children.into_view_once()}}
    }
}

/// The styles a paragraph run can be set in.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Run {
    Plain,
    Code,
    Bold,
}

/// Splits `text` into runs at backticks and double asterisks.
fn split_runs(text: &str) -> Vec<(Run, String)> {
    let mut runs = Vec::new();
    let mut current = String::new();
    let mut kind = Run::Plain;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let toggle = match c {
            '`' if kind != Run::Bold => Some(Run::Code),
            '*' if kind != Run::Code && chars.peek() == Some(&'*') => {
                chars.next();
                Some(Run::Bold)
            }
            _ => None,
        };
        match toggle {
            Some(mark) => {
                if !current.is_empty() {
                    runs.push((kind, core::mem::take(&mut current)));
                }
                kind = if kind == mark { Run::Plain } else { mark };
            }
            None => current.push(c),
        }
    }
    if !current.is_empty() {
        runs.push((kind, current));
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::{Run, split_runs};

    #[test]
    fn code_and_bold_runs_split_out() {
        let runs = split_runs("Use `Binding` for **two-way** state.");
        assert_eq!(
            runs,
            vec![
                (Run::Plain, "Use ".to_owned()),
                (Run::Code, "Binding".to_owned()),
                (Run::Plain, " for ".to_owned()),
                (Run::Bold, "two-way".to_owned()),
                (Run::Plain, " state.".to_owned()),
            ]
        );
    }
}
