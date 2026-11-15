use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::{LocalStorage, UnsyncCallback};
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The most of one product a single order takes.
const MAX: u32 = 9;

/// A minus button, the count and a plus button, joined into one control.
///
/// The stepper owns no state: it shows `value` and proposes the next one through `on_change`,
/// so the cart stays the single owner of every quantity.
#[component]
pub fn QuantityStepper(
    #[prop(into)] value: Signal<u32, LocalStorage>,
    on_change: UnsyncCallback<u32>,
    #[prop(into)] label: String,
) -> impl IntoView {
    let at_max = Signal::derive_local(move || value.get() >= MAX);

    view! {
        ButtonGroup(class = "shop-stepper", a11y:label = label) {
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::IconSm,
                class = "shop-stepper__less",
                a11y:label = "Decrease quantity",
                on:click = move |_| on_change.run(value.get_untracked().saturating_sub(1))
            ) {
                Lucide(icon = lucide::MINUS, size = IconSize::Sm)
            }
            ButtonGroupText(class = "shop-stepper__value") {{move || value.get().to_string()}}
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::IconSm,
                class = "shop-stepper__more",
                disabled = at_max,
                a11y:label = "Increase quantity",
                on:click = move |_| on_change.run((value.get_untracked() + 1).min(MAX))
            ) {
                Lucide(icon = lucide::PLUS, size = IconSize::Sm)
            }
        }
    }
}
