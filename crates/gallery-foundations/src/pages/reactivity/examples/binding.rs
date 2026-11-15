use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn BindingPaths() -> impl IntoView {
    install_stylesheet("example-reactivity-binding", include_str!("binding.css"));

    // Uncontrolled: the slider owns its value. `on_change` only observes.
    let last_seen = RwSignal::new(30.0);

    // Writable: a signal shared by the slider and anything else that reads or writes it.
    let shared = RwSignal::new_local(50.0);

    // Controlled: the caller decides. The slider proposes a value; the writer may refuse it.
    let capped = RwSignal::new_local(20.0);
    let cap_at_sixty = move |next: f64| capped.set(next.min(60.0));

    view! {
        box(class = "binding") {
            column(class = "binding__cell") {
                text(class = "binding__title") {"Uncontrolled"}
                text(class = "binding__code") {"default_value = 30.0"}
                Slider(
                    default_value = 30.0,
                    label = "Uncontrolled",
                    on_change = UnsyncCallback::new(move |value: f64| last_seen.set(value))
                )
                text(class = "binding__value") {
                    {move || format!("on_change saw {:.0}", last_seen.get())}
                }
            }
            column(class = "binding__cell") {
                text(class = "binding__title") {"Writable signal"}
                text(class = "binding__code") {"value = shared"}
                Slider(value = shared, label = "Writable")
                row(class = "binding__actions") {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Xs,
                        on:click = move |_| shared.update(|v| *v = (*v - 10.0).max(0.0))
                    ) {"−10"}
                    text(class = "binding__value") {{move || format!("{:.0}", shared.get())}}
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Xs,
                        on:click = move |_| shared.update(|v| *v = (*v + 10.0).min(100.0))
                    ) {"+10"}
                }
            }
            column(class = "binding__cell") {
                text(class = "binding__title") {"Controlled"}
                text(class = "binding__code") {"Binding::controlled(read, write)"}
                Slider(value = Binding::controlled(capped, cap_at_sixty), label = "Controlled")
                text(class = "binding__value") {
                    {move || format!("{:.0}, the writer caps it at 60", capped.get())}
                }
            }
        }
    }
}
