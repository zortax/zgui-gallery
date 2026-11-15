use gallery_kit::icons::LucideProps;
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// One choice of a radio group, as a whole row: the radio, an icon, a name and a line under it.
/// Pressing anywhere on the row chooses it; the radio is what the keyboard moves between.
#[component]
pub fn ChoiceRow(
    value: &'static str,
    icon: &'static str,
    name: &'static str,
    #[prop(into)] detail: Signal<String, LocalStorage>,
    #[prop(into, default = Signal::stored_local(false))] disabled: Signal<bool, LocalStorage>,
    on_choose: UnsyncCallback<()>,
) -> impl IntoView {
    let label = NodeRef::new();

    view! {
        row(
            class = "qs-choice",
            attr:data-value = value,
            attr:data-disabled = move || Some(disabled.get().to_string()),
            on:click = move |_| {
                if !disabled.get_untracked() {
                    on_choose.run(());
                }
            }
        ) {
            RadioGroupItem(value = value, labelled_by = label, disabled = disabled, class = "qs-choice__radio")
            box(class = "qs-choice__icon") { Lucide(icon = icon) }
            column(class = "qs-choice__text", node_ref = label) {
                text(class = "qs-choice__name") {{name}}
                text(class = "qs-choice__detail") {{move || detail.get()}}
            }
        }
    }
}
