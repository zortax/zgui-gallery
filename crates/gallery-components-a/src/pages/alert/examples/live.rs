use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("live.css");

#[derive(Copy, Clone, PartialEq)]
enum Outcome {
    Pending,
    Saved,
    Rejected,
}

#[component]
pub fn AlertLive() -> impl IntoView {
    install_stylesheet("example-alert-live", CSS);
    let handle = RwSignal::new_local(String::new());
    let outcome = RwSignal::new_local(Outcome::Pending);
    let save = move |_: &mut EventCx<'_, events::Click>| {
        let ok = handle.with_untracked(|h| h.len() >= 3 && !h.contains(' '));
        outcome.set(if ok {
            Outcome::Saved
        } else {
            Outcome::Rejected
        });
    };

    view! {
        column(class = "live-form") {
            row(class = "live-form__row") {
                Input(value = handle, placeholder = "Choose a username", label = "Username")
                Button(on:click = save) {"Save"}
            }
            // These alerts appear in response to the press, so they keep the default
            // `live = true` and a screen reader announces them as they arrive.
            if move || outcome.get() == Outcome::Rejected {
                Alert(variant = AlertVariant::Destructive) {
                    AlertTitle {"That username cannot be used"}
                    AlertDescription {"Use at least three characters and no spaces."}
                }
            } else {}
            if move || outcome.get() == Outcome::Saved {
                Alert {
                    AlertTitle {"Username saved"}
                    AlertDescription {{move || format!("You are now @{}.", handle.get())}}
                }
            } else {}
        }
    }
}
