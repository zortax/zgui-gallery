use zgui::prelude::*;
use zgui::{component, view};

/// One fact in a preview: a label and its value, which ellipsizes rather than wraps, in the
/// monospaced face for codes and numbers.
#[component]
pub fn MetaRow(
    label: &'static str,
    value: Signal<String, LocalStorage>,
    #[prop(default = false)] mono: bool,
) -> impl IntoView {
    view! {
        row(class = "launcher-meta") {
            text(class = "launcher-meta__label") {{label}}
            text(
                class = "launcher-meta__value",
                attr:data-mono = mono.then(|| "true".to_owned())
            ) {{move || value.get()}}
        }
    }
}

/// Fixed facts as rows, for a list that is rebuilt whenever its item changes.
pub fn meta_rows(facts: Vec<(&'static str, String)>, mono: bool) -> Vec<AnyView> {
    facts
        .into_iter()
        .map(|(label, value)| {
            AnyView::new(view! {
                MetaRow(label = label, value = Signal::derive_local(move || value.clone()), mono = mono)
            })
        })
        .collect()
}
