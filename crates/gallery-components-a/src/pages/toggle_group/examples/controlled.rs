use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("controlled.css");

const DAYS: [(&str, &str); 7] = [
    ("mon", "Mon"),
    ("tue", "Tue"),
    ("wed", "Wed"),
    ("thu", "Thu"),
    ("fri", "Fri"),
    ("sat", "Sat"),
    ("sun", "Sun"),
];

#[component]
pub fn ToggleGroupControlled() -> impl IntoView {
    install_stylesheet("example-toggle-group-controlled", CSS);
    let days = RwSignal::new_local(vec!["mon".to_owned(), "wed".to_owned(), "fri".to_owned()]);
    // Controlled: every change is a proposal. This one keeps at least one day chosen.
    let binding = Binding::controlled(days, move |next: Vec<String>| {
        if !next.is_empty() {
            days.set(next);
        }
    });
    let summary = move || {
        let on = days.get();
        let names = DAYS
            .iter()
            .filter(|(value, _)| on.iter().any(|d| d == value))
            .map(|(_, name)| *name)
            .collect::<Vec<_>>();
        format!("Repeats every {}", names.join(", "))
    };

    view! {
        column(class = "schedule") {
            ToggleGroup(
                value = binding,
                selection = ToggleSelection::Multiple,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                spacing = 1.0,
                label = "Repeat on"
            ) {
                {DAYS
                    .iter()
                    .map(|(value, name)| {
                        view! { ToggleGroupItem(value = *value, class = "schedule__day") {{*name}} }
                            .into_view()
                    })
                    .collect::<Vec<_>>()}
            }
            text(class = "schedule__summary") {{summary}}
            row(class = "doc-row") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| {
                        days.set(["mon", "tue", "wed", "thu", "fri"].map(str::to_owned).to_vec())
                    }
                ) {
                    "Weekdays"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| days.set(DAYS.map(|(value, _)| value.to_owned()).to_vec())
                ) {
                    "Every day"
                }
            }
        }
    }
}
