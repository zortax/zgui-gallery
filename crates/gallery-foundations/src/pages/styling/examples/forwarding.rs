use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

/// A chip that forwards whatever its caller writes: classes, listeners, `a11y:` data, `var:`
/// and `attr:` entries all arrive in one `Attrs` bundle.
#[component]
fn Chip(
    #[prop(into)] label: String,
    #[prop(into, optional)] class: Classes,
    #[prop(attrs)] attrs: Attrs,
) -> impl IntoView {
    install_stylesheet("example-styling-forwarding", include_str!("forwarding.css"));
    view! {
        // The bundle comes after the chip's own attributes, so the caller's entries win; the
        // caller's classes are merged after the chip's own.
        control(
            class = "chip",
            tabindex = Focus::Sequential,
            a11y:role = Role::Button,
            {..attrs},
            class = class
        ) {
            Lucide(icon = lucide::HASH, size = IconSize::Sm)
            text {{label}}
        }
    }
}

#[component]
pub fn ForwardedChips() -> impl IntoView {
    let picked = RwSignal::new("none");

    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Chip(label = "rust", var:--chip-hue = "25", on:click = move |_| picked.set("rust"))
                Chip(
                    label = "design",
                    var:--chip-hue = "300",
                    on:click = move |_| picked.set("design")
                )
                Chip(
                    label = "zgui",
                    class = "chip--loud",
                    a11y:description = "The framework this gallery is about",
                    attr:data-featured = "true",
                    on:click = move |_| picked.set("zgui"),
                    var:--chip-hue = "250"
                )
            }
            text {{move || format!("Last pressed: {}", picked.get())}}
        }
    }
}
