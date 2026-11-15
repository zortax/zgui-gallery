use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::CATEGORIES;
use super::synth::Synth;

/// The browser's list: one group per category, factory presets first and saved ones after,
/// marked. `SelectContent` rebuilds its children each time the list opens, so a preset saved
/// since shows up the next time.
#[component]
pub fn PresetOptions(synth: Synth) -> impl IntoView {
    let entries = synth.library.entries.get_untracked();
    let groups = CATEGORIES
        .iter()
        .map(|category| {
            let items = entries
                .iter()
                .filter(|e| e.category == *category)
                .map(|e| {
                    let (id, name) = (e.id.to_string(), e.name.clone());
                    let mark = e
                        .user
                        .then(|| view! { text(class = "syn-option__user") {"User"} }.into_view());
                    view! {
                        SelectItem(value = id, text = name.clone(), class = "syn-option") {
                            text(class = "syn-option__name") {{name}}
                            {mark}
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>();
            view! {
                SelectGroup(label = *category) {
                    SelectLabel {{*category}}
                    {items}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! { {groups} }
}
