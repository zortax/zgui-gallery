use zgui::prelude::*;
use zgui::{component, view};

use super::data::{FORMAT, SESSION, TRACKS};
use super::mixer::Mixer;

/// The line along the bottom: the session and its format, what is selected, and two lights
/// that show when anything is soloed or has clipped. The lights are always there and only
/// change colour, and the selection takes the slack and ellipsizes.
#[component]
pub fn StatusBar(mixer: Mixer) -> impl IntoView {
    let selection = move || {
        let selected = mixer.selection.get();
        let names = selected
            .iter()
            .filter(|at| *at < TRACKS)
            .map(|at| mixer.track(at).name)
            .collect::<Vec<_>>();
        match names.as_slice() {
            [] => "No strips selected · click a name to select".to_owned(),
            [one] => format!("{one} selected · Ctrl-click names to group faders"),
            [first, rest @ ..] => format!(
                "{first} and {} more selected · their faders move together",
                rest.len()
            ),
        }
    };
    let on = |lit: bool| lit.then(|| "true".to_owned());
    view! {
        row(class = "mx-status", a11y:role = {Role::Status}) {
            text(class = "mx-status__session") {{SESSION}}
            text(class = "mx-status__format") {{FORMAT}}
            box(class = "mx-status__divider")
            text(class = "mx-status__selection") {{move || selection()}}
            row(
                class = "mx-status__light",
                attr:data-kind = "solo",
                attr:data-on = move || on(mixer.any_solo())
            ) {
                box(class = "mx-status__dot")
                text {"Solo"}
            }
            row(
                class = "mx-status__light",
                attr:data-kind = "clip",
                attr:data-on = move || on(mixer.any_clip())
            ) {
                box(class = "mx-status__dot")
                text {"Clip"}
            }
        }
    }
}
