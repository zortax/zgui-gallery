use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::pointer::flag;

/// A layer's eye or padlock. Both glyphs share one stacked cell, so the toggle never changes
/// size; the "off" state is the one that stands out.
#[component]
pub fn LayerToggle(
    on: Signal<bool, LocalStorage>,
    on_icon: &'static str,
    off_icon: &'static str,
    /// What pressing it does while it is on, and while it is off.
    on_label: &'static str,
    off_label: &'static str,
    #[prop(into, optional)] class: Classes,
    #[prop(attrs)] attrs: Attrs,
) -> impl IntoView {
    view! {
        control(
            class = "ps-toggle",
            class = class,
            tabindex = Focus::Sequential,
            attr:data-off = move || flag(!on.get()),
            a11y:role = {Role::Button},
            a11y:label = move || if on.get() { on_label } else { off_label },
            {..attrs}
        ) {
            stack(class = "ps-swap") {
                box(class = "ps-swap__item", attr:data-shown = move || flag(on.get())) {
                    Lucide(icon = on_icon, size = IconSize::Sm)
                }
                box(class = "ps-swap__item", attr:data-shown = move || flag(!on.get())) {
                    Lucide(icon = off_icon, size = IconSize::Sm)
                }
            }
        }
    }
}
