use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

/// One direction's rate in the Speed column: an arrow, the number right-aligned in its slot
/// and the unit in its own, or "—" when the direction does not apply now.
#[component]
pub fn RateLine(
    icon: &'static str,
    /// Which colour the arrow takes.
    tone: &'static str,
    value: Signal<Option<(String, &'static str)>, LocalStorage>,
) -> impl IntoView {
    let number = move || value.with(|v| v.as_ref().map_or_else(|| "—".to_owned(), |v| v.0.clone()));
    let unit = move || value.with(|v| v.as_ref().map_or("", |v| v.1));
    let idle = move || value.with(Option::is_none).then(|| "true".to_owned());

    view! {
        row(class = "xfer-rate", attr:data-tone = tone, attr:data-idle = idle) {
            Lucide(icon = icon, size = IconSize::Sm, class = "xfer-rate__arrow")
            text(class = "xfer-amount__number") {{number}}
            text(class = "xfer-amount__unit") {{unit}}
        }
    }
}
