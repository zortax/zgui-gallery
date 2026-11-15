use zgui::prelude::*;
use zgui::{component, view};

use super::inline::{Inline, parse};
use super::kb::Kb;

/// The runs of one line of text, as inline text that wraps.
///
/// A wiki link opens its note (with Ctrl, in a new tab), or makes the note when no note has its
/// title yet, which is why such a link is drawn fainter. A tag opens the quick switcher on the
/// notes that have it.
#[component]
pub fn Inlines(kb: Kb, #[prop(into)] text: String) -> impl IntoView {
    parse(&text)
        .into_iter()
        .map(|run| match run {
            Inline::Text(text) => AnyView::new(view! { text {{text}} }),
            Inline::Strong(text) => AnyView::new(view! { text(class = "kb-md-strong") {{text}} }),
            Inline::Emphasis(text) => AnyView::new(view! { text(class = "kb-md-em") {{text}} }),
            Inline::Code(text) => AnyView::new(view! { text(class = "kb-md-code-span") {{text}} }),
            Inline::Mark(text) => AnyView::new(view! { text(class = "kb-md-mark") {{text}} }),
            Inline::Wiki { target, label } => AnyView::new(view! { WikiLink(kb = kb, target = target, label = label) }),
            Inline::Link { label, url } => AnyView::new(view! {
                text(class = "kb-md-link", a11y:role = {Role::Link}, a11y:description = url) {{label}}
            }),
            Inline::Tag(tag) => {
                let query = format!("#{tag}");
                AnyView::new(view! {
                    text(
                        class = "kb-md-tag",
                        a11y:role = {Role::Link},
                        on:click = move |ev| {
                            ev.stop_propagation();
                            kb.open_switcher(&query);
                        }
                    ) {{format!("#{tag}")}}
                })
            }
        })
        .collect::<Vec<_>>()
}

#[component]
fn WikiLink(kb: Kb, target: String, label: String) -> impl IntoView {
    let title = StoredValue::new_local(target);
    let missing = move || title.with_value(|t| kb.resolve(t).is_none());
    view! {
        text(
            class = "kb-md-wiki",
            attr:data-missing = move || missing().then(|| "true".to_owned()),
            a11y:role = {Role::Link},
            on:click = move |ev| {
                if ev.button != Some(PointerButton::Secondary) {
                    ev.stop_propagation();
                    let target = title.get_value();
                    kb.follow(&target, ev.modifiers.primary());
                }
            }
        ) {{label}}
    }
}
