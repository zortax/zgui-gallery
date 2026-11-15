use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::choice_options::ChoiceOptionsProps;

/// A small `Select` over one of the synth's choices: a waveform, an LFO shape, a modulation
/// source or destination.
#[component]
pub fn ChoiceSelect(
    /// The chosen key.
    #[prop(into)]
    value: Binding<String>,
    /// Every key and its label.
    options: fn() -> Vec<(&'static str, &'static str)>,
    /// What a reader hears the select called.
    #[prop(into)]
    label: String,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    view! {
        Select(value = value) {
            SelectTrigger(size = SelectTriggerSize::Sm, label = label, class = class) {
                SelectValue()
            }
            SelectContent(class = "syn-choices") {
                ChoiceOptions(options = options)
            }
        }
    }
}

/// A binding that shows a choice signal's key and writes back the choice a key names.
pub fn bind<T: Copy + 'static>(
    signal: RwSignal<T, LocalStorage>,
    key: fn(T) -> &'static str,
    from_key: fn(&str) -> Option<T>,
) -> Binding<String> {
    Binding::controlled(
        Signal::derive_local(move || key(signal.get()).to_owned()),
        move |picked: String| {
            if let Some(choice) = from_key(&picked) {
                signal.set(choice);
            }
        },
    )
}
