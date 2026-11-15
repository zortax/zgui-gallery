use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("invalid.css");

#[component]
pub fn InputInvalid() -> impl IntoView {
    install_stylesheet("example-input-invalid", CSS);
    let name = NodeRef::new();
    let field = NodeRef::new();
    let email = RwSignal::new_local("ada@".to_owned());
    let wrong = Signal::derive_local(move || {
        let text = email.get();
        let (user, domain) = text.split_once('@').unwrap_or((&text, ""));
        user.is_empty() || !domain.contains('.')
    });

    view! {
        column(class = "doc-stack") {
            Label(node_ref = name, control = field) {"Email"}
            Input(node_ref = field, labelled_by = name, value = email, invalid = wrong)
            if move || wrong.get() {
                row(class = "input-error") {
                    Lucide(icon = lucide::CIRCLE_ALERT, size = IconSize::Sm, class = "input-error__icon")
                    text {"Enter an address like name@example.com."}
                }
            } else {
                text(class = "input-ok") {"Looks good."}
            }
        }
    }
}
