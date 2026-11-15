use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::inlines::InlinesProps;
use super::kb::Kb;
use super::scan::list_value;

/// The note's front matter as Obsidian shows it: one row per property, with tags as chips that
/// open the quick switcher on their notes, and links that open theirs.
#[component]
pub fn Properties(kb: Kb) -> impl IntoView {
    let props = move || kb.parsed.with(|note| note.props.clone());
    view! {
        column(
            class = "kb-props",
            attr:data-empty = move || props().is_empty().then(|| "true".to_owned())
        ) {
            for prop in move || props(), key = |prop: &(String, String)| prop.clone() {
                Property(kb = kb, name = prop.0, value = prop.1)
            }
        }
    }
}

#[component]
fn Property(kb: Kb, name: String, value: String) -> impl IntoView {
    let icon = match name.as_str() {
        "tags" => lucide::TAG,
        "status" => lucide::CIRCLE_CHECK,
        "created" | "started" | "finished" | "updated" | "due" => lucide::CALENDAR,
        _ => lucide::TEXT_ALIGN_START,
    };
    let value = if name == "tags" {
        let chips = list_value(&value)
            .into_iter()
            .map(|tag| {
                let query = format!("#{tag}");
                view! {
                    control(
                        class = "kb-props__tag",
                        a11y:role = {Role::Link},
                        on:click = move |_| kb.open_switcher(&query)
                    ) {{tag}}
                }
                .into_view()
            })
            .collect::<Vec<_>>();
        AnyView::new(view! { row(class = "kb-props__tags") {{chips}} })
    } else {
        let text = value.trim_matches('"').to_owned();
        AnyView::new(view! { box(class = "kb-props__value") { Inlines(kb = kb, text = text) } })
    };
    view! {
        row(class = "kb-props__row") {
            row(class = "kb-props__name") {
                Lucide(icon = icon, size = IconSize::Sm)
                text {{name}}
            }
            {value}
        }
    }
}
