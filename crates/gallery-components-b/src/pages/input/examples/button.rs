use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("button.css");

#[component]
pub fn InputWithButton() -> impl IntoView {
    install_stylesheet("example-input-button", CSS);
    let email = RwSignal::new_local(String::new());
    let subscribed = RwSignal::new_local(None::<String>);
    let subscribe = move || {
        let address = email.get_untracked();
        if address.contains('@') {
            subscribed.set(Some(address));
            email.set(String::new());
        }
    };

    view! {
        column(class = "newsletter") {
            text(class = "newsletter__title") {"The zgui changelog"}
            text(class = "newsletter__lead") {"One email a month. New components, no noise."}
            row(class = "newsletter__row") {
                Input(
                    label = "Email address",
                    value = email,
                    placeholder = "you@example.com",
                    on:key_down = move |ev| {
                        if matches!(ev.key, Key::Named(NamedKey::Enter)) {
                            subscribe();
                        }
                    }
                )
                Button(on:click = move |_| subscribe()) {"Subscribe"}
            }
            if move || subscribed.with(Option::is_some) {
                row(class = "newsletter__done") {
                    Lucide(icon = lucide::CIRCLE_CHECK, size = IconSize::Sm)
                    text {{move || format!("Subscribed {}", subscribed.get().unwrap_or_default())}}
                }
            } else {}
        }
    }
}
