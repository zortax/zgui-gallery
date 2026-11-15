use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::choice_options::ChoiceOptionsProps;
use super::data::CATEGORIES;
use super::library::NAME_LIMIT;
use super::pointer::flag;
use super::synth::Synth;

/// The save dialog's fields and buttons. What is wrong with the name shows on a line that is
/// always there and only fades in, so the buttons under it never move; Save is disabled while
/// there is something wrong, and Enter in the name saves.
#[component]
pub fn SaveForm(
    synth: Synth,
    name: RwSignal<String, LocalStorage>,
    category: RwSignal<String, LocalStorage>,
    open: RwSignal<bool, LocalStorage>,
) -> impl IntoView {
    let field = NodeRef::new();
    let problem = move || synth.library.problem(&name.get(), &category.get());
    let save = move || {
        let filed = CATEGORIES.iter().find(|c| **c == category.get_untracked());
        if let Some(filed) = filed
            && synth.save_as(&name.get_untracked(), filed)
        {
            open.set(false);
        }
    };
    // The line keeps its last message while it fades out, rather than emptying first.
    let last = StoredValue::new_local("\u{a0}".to_owned());
    let message = move || match problem() {
        Some(problem) => {
            last.set_value(problem.clone());
            problem
        }
        None => last.get_value(),
    };
    let length = move || name.with(|n| n.trim().chars().count());

    view! {
        column(class = "syn-save__form") {
            column(class = "syn-save__field") {
                row(class = "syn-save__labels") {
                    Label(class = "syn-save__label") {"Name"}
                    text(
                        class = "syn-save__count",
                        attr:data-over = move || flag(length() > NAME_LIMIT)
                    ) {
                        {move || format!("{} / {NAME_LIMIT}", length())}
                    }
                }
                Input(
                    node_ref = field,
                    value = name,
                    label = "Preset name",
                    invalid = Signal::derive_local(move || problem().is_some()),
                    class = "syn-save__name",
                    on:key_down = move |ev| {
                        if matches!(ev.key, Key::Named(NamedKey::Enter)) {
                            ev.prevent_default();
                            save();
                        }
                    }
                )
            }
            column(class = "syn-save__field") {
                Label(class = "syn-save__label") {"Category"}
                Select(value = category) {
                    SelectTrigger(label = "Category", class = "syn-save__category") {
                        SelectValue()
                    }
                    SelectContent {
                        ChoiceOptions(options = || CATEGORIES.iter().map(|c| (*c, *c)).collect())
                    }
                }
            }
            text(
                class = "syn-save__message",
                attr:data-shown = move || flag(problem().is_some()),
                a11y:live = zgui::vocab::Live::Polite
            ) {
                {move || message()}
            }
            DialogFooter {
                DialogClose(variant = ButtonVariant::Outline) {"Cancel"}
                Button(
                    class = "syn-save__confirm",
                    disabled = Signal::derive_local(move || problem().is_some()),
                    on:click = move |_| save()
                ) {
                    "Save"
                }
            }
        }
    }
}
