use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::prelude::*;

#[component]
pub fn PresenceCard() -> impl IntoView {
    install_stylesheet("example-motion-presence", include_str!("presence.css"));
    let shown = RwSignal::new_local(true);
    // The element whose animation decides when the content may leave.
    let surface = NodeRef::new();

    view! {
        column(class = "presence") {
            Button(
                variant = ButtonVariant::Outline,
                on:click = move |_| shown.update(|s| *s = !*s)
            ) {
                {move || if shown.get() { "Dismiss" } else { "Show again" }}
            }
            box(class = "presence__slot") {
                // When `present` turns false the content stays mounted, its state becomes
                // closed, and it unmounts once the exit transition on `surface` ends.
                Presence(present = shown, surface = surface) {
                    Notice(
                        surface = surface,
                        on_close = UnsyncCallback::new(move |()| shown.set(false))
                    )
                }
            }
        }
    }
}

/// Its own component, because `use_presence` reads a context that `Presence` provides.
#[component]
fn Notice(surface: NodeRef, on_close: UnsyncCallback<()>) -> impl IntoView {
    let presence = use_presence();

    view! {
        row(
            class = "notice",
            node_ref = surface,
            attr:data-state = move || presence.map(|p| p.state_name().to_owned())
        ) {
            Lucide(icon = lucide::PARTY_POPPER, size = IconSize::Lg, class = "notice__icon")
            column(class = "notice__text") {
                text(class = "notice__title") {"Release 0.1 is out"}
                text(class = "notice__body") {"It fades in with keyframes and out with Presence."}
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                a11y:label = "Close",
                on:click = move |_| on_close.run(())
            ) {
                Lucide(icon = lucide::X)
            }
        }
    }
}
