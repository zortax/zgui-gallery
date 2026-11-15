use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("signal.css");

const TEMPLATES: [(&str, &str); 3] = [
    (
        "Thanks",
        "Thanks for the report! We have reproduced it and a fix is on its way.",
    ),
    (
        "Need info",
        "Could you share the version you are running and the steps you took?",
    ),
    (
        "Closing",
        "Closing this for now. Reply here if the problem comes back.",
    ),
];

#[component]
pub fn TextareaSignal() -> impl IntoView {
    install_stylesheet("example-textarea-signal", CSS);
    // Shared both ways: the buttons write the signal and the area shows it; typing writes it back.
    let reply = RwSignal::new_local(String::new());
    let empty = Signal::derive_local(move || reply.with(|text| text.trim().is_empty()));

    view! {
        column(class = "textarea-reply") {
            row(class = "textarea-reply__templates") {
                {TEMPLATES
                    .iter()
                    .map(|(name, body)| {
                        view! {
                            Button(
                                variant = ButtonVariant::Outline,
                                size = ButtonSize::Xs,
                                on:click = move |_| reply.set((*body).to_owned())
                            ) {{*name}}
                        }
                        .into_view()
                    })
                    .collect::<Vec<_>>()}
            }
            Textarea(label = "Reply", value = reply, placeholder = "Write a reply, or pick one")
            row(class = "textarea-reply__footer") {
                text {{move || format!("{} characters", reply.with(|text| text.chars().count()))}}
                Button(
                    size = ButtonSize::Sm,
                    disabled = empty,
                    on:click = move |_| reply.set(String::new())
                ) {"Send reply"}
            }
        }
    }
}
