use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui::radio_group::RadioContext;

const CSS: &str = include_str!("choices.css");

#[component]
pub fn FieldChoices() -> impl IntoView {
    install_stylesheet("example-field-choices", CSS);
    let plan = RwSignal::new_local(String::from("pro"));

    view! {
        FieldSet {
            FieldLegend(variant = FieldLegendVariant::Label) {"Plan"}
            FieldDescription {"You can change plans at any time."}
            RadioGroup(value = plan, label = "Plan", class = "plan-cards") {
                PlanCard(value = "hobby", title = "Hobby", detail = "One project. Free.")
                PlanCard(value = "pro", title = "Pro", detail = "Unlimited projects. $12/mo.")
                PlanCard(value = "team", title = "Team", detail = "Workspaces and SSO. $40/mo.")
            }
        }
    }
}

/// One plan: a radio and its words, drawn as a card that is highlighted while chosen.
#[component]
fn PlanCard(value: &'static str, title: &'static str, detail: &'static str) -> impl IntoView {
    let group = RadioContext::current();
    let chosen = move || group.is_some_and(|group| group.is_chosen(value));

    view! {
        // The whole card chooses the plan, not only the radio.
        box(
            class = "plan-card",
            attr:data-chosen = move || chosen().then(|| "true".to_owned()),
            on:click = move |_| {
                if let Some(group) = group {
                    group.choose(value);
                }
            }
        ) {
            Field(orientation = FieldOrientation::Horizontal) {
                FieldContent {
                    FieldTitle {{title}}
                    FieldDescription {{detail}}
                }
                RadioGroupItem(value = value, label = title)
            }
        }
    }
}
