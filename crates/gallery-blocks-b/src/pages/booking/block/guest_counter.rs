use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// A count with minus and plus buttons that stop at `min` and `max`.
#[component]
pub fn GuestCounter(
    #[prop(into)] label: String,
    #[prop(into)] note: String,
    count: RwSignal<u32, LocalStorage>,
    min: u32,
    max: u32,
) -> impl IntoView {
    let fewer = Signal::derive_local(move || count.get() <= min);
    let more = Signal::derive_local(move || count.get() >= max);

    view! {
        row(class = "booking-counter") {
            column(class = "booking-counter__label") {
                text(class = "booking-counter__name") {{label.clone()}}
                text(class = "booking-counter__note") {{note}}
            }
            spacer()
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::IconSm,
                class = "booking-counter__step",
                disabled = fewer,
                a11y:label = format!("Fewer {}", label.to_lowercase()),
                on:click = move |_| count.update(|n| *n = n.saturating_sub(1).max(min))
            ) {
                Lucide(icon = lucide::MINUS)
            }
            text(class = "booking-counter__value", a11y:live = zgui::vocab::Live::Polite) {
                {move || count.get().to_string()}
            }
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::IconSm,
                class = "booking-counter__step",
                disabled = more,
                a11y:label = format!("More {}", label.to_lowercase()),
                on:click = move |_| count.update(|n| *n = (*n + 1).min(max))
            ) {
                Lucide(icon = lucide::PLUS)
            }
        }
    }
}
