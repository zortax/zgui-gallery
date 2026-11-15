use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

/// Alternative icons in one grid cell, of which `shown` is visible.
///
/// Every icon stays mounted and they all share the cell, so the slot is as large as the largest
/// and swapping one for another cross-fades in place: nothing beside it moves.
#[component]
pub fn IconSlot(
    icons: &'static [&'static str],
    shown: Signal<usize, LocalStorage>,
    #[prop(default = IconSize::Md)] size: IconSize,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    let layers = icons
        .iter()
        .enumerate()
        .map(|(n, icon)| {
            view! {
                box(
                    class = "qs-swap__icon",
                    attr:data-on = move || (shown.get() == n).then(|| "true".to_owned())
                ) {
                    Lucide(icon = *icon, size = size)
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        stack(class = "qs-swap", class = class, a11y:hidden = true) {
            {layers}
        }
    }
}
