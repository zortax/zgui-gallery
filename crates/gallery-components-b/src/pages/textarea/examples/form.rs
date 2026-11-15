use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("form.css");

#[component]
pub fn TextareaFeedback() -> impl IntoView {
    install_stylesheet("example-textarea-form", CSS);
    let subject = RwSignal::new_local(String::new());
    let details = RwSignal::new_local(String::new());
    let sent = RwSignal::new_local(false);
    let incomplete = Signal::derive_local(move || {
        subject.with(|s| s.trim().is_empty()) || details.with(|d| d.trim().len() < 10)
    });
    let subject_label = NodeRef::new();
    let subject_field = NodeRef::new();
    let details_label = NodeRef::new();
    let details_field = NodeRef::new();

    view! {
        Card(class = "feedback") {
            CardHeader {
                CardTitle {"Report an issue"}
                CardDescription {"What went wrong? We read every report."}
            }
            CardContent {
                column(class = "feedback__fields") {
                    column(class = "feedback__field") {
                        Label(node_ref = subject_label, control = subject_field) {"Subject"}
                        Input(
                            node_ref = subject_field,
                            labelled_by = subject_label,
                            value = subject,
                            placeholder = "The date picker closes too early"
                        )
                    }
                    column(class = "feedback__field") {
                        Label(node_ref = details_label, control = details_field) {"Details"}
                        Textarea(
                            node_ref = details_field,
                            labelled_by = details_label,
                            value = details,
                            class = "feedback__details",
                            placeholder = "What did you expect, and what happened instead?"
                        )
                    }
                }
            }
            CardFooter(class = "feedback__footer") {
                if move || sent.get() {
                    row(class = "feedback__sent") {
                        Lucide(icon = lucide::CIRCLE_CHECK, size = IconSize::Sm)
                        text {"Report sent"}
                    }
                } else {}
                Button(
                    variant = ButtonVariant::Ghost,
                    on:click = move |_| {
                        subject.set(String::new());
                        details.set(String::new());
                        sent.set(false);
                    }
                ) {"Clear"}
                Button(disabled = incomplete, on:click = move |_| sent.set(true)) {
                    Lucide(icon = lucide::SEND)
                    "Send report"
                }
            }
        }
    }
}
