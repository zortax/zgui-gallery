use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::prelude::*;

#[component]
pub fn FocusTrapPanel() -> impl IntoView {
    install_stylesheet("example-a11y-focus-trap", include_str!("focus_trap.css"));
    let trapped = RwSignal::new_local(false);

    view! {
        column(class = "trap") {
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                on:click = move |_| trapped.set(true)
            ) {"Trap focus in the panel"}
            // While trapped, Tab and Shift+Tab cycle inside. MODAL also moves focus in on
            // install and returns it to where it was when the trap is released.
            FocusScope(
                trapped = trapped,
                options = FocusTrapOptions::MODAL,
                class = "trap__scope"
            ) {
                column(
                    class = "trap__panel",
                    class:trapped = trapped,
                    on:key_down = move |ev| {
                        if ev.key == Key::Named(NamedKey::Escape) {
                            trapped.set(false);
                        }
                    }
                ) {
                    row(class = "trap__head") {
                        text(class = "trap__title") {"Sign in"}
                        Badge(variant = BadgeVariant::Outline) {
                            {move || if trapped.get() { "trapped · Esc releases" } else { "free" }}
                        }
                    }
                    Input(placeholder = "Email", label = "Email")
                    Input(placeholder = "Password", label = "Password")
                    row(class = "trap__actions") {
                        Button(
                            variant = ButtonVariant::Ghost,
                            on:click = move |_| trapped.set(false)
                        ) {"Release"}
                        Button {"Continue"}
                    }
                }
            }
        }
    }
}
