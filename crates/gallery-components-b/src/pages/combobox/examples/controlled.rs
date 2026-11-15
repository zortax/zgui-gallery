use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

const PEOPLE: [(&str, &str, bool); 5] = [
    ("ada", "Ada Lovelace", false),
    ("grace", "Grace Hopper", true),
    ("alan", "Alan Turing", false),
    ("katherine", "Katherine Johnson", false),
    ("edsger", "Edsger Dijkstra", true),
];

#[component]
pub fn ComboboxControlled() -> impl IntoView {
    install_stylesheet("example-combobox-state", CSS);
    let reviewer = RwSignal::new_local(String::from("ada"));
    let notice = RwSignal::new_local(None::<&'static str>);
    // The parent decides: people on leave cannot be picked as reviewer.
    let binding = Binding::controlled(reviewer, move |next: String| {
        match PEOPLE.iter().find(|(value, _, _)| *value == next) {
            Some((_, name, true)) => notice.set(Some(name)),
            _ => {
                notice.set(None);
                reviewer.set(next);
            }
        }
    });

    view! {
        column(class = "doc-stack") {
            Combobox(value = binding) {
                ComboboxInput(placeholder = "Request a review…", label = "Reviewer")
                ComboboxContent {
                    {PEOPLE
                        .iter()
                        .map(|(value, name, away)| {
                            let shown = match away {
                                true => format!("{name} · on leave"),
                                false => name.to_string(),
                            };
                            view! { ComboboxItem(value = *value, text = *name) {{shown.clone()}} }
                                .into_view()
                        })
                        .collect::<Vec<_>>()}
                }
            }
            row(class = "combobox-state") {
                text {"reviewer"}
                text(class = "combobox-state__value") {{move || reviewer.get()}}
                {move || notice.get().map(|name| format!("{name} is on leave this week."))}
            }
        }
    }
}
