use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("signal.css");

#[component]
pub fn SliderSignal() -> impl IntoView {
    install_stylesheet("example-slider-signal", CSS);
    // One signal, two controls: the slider binds it directly, the number field through a
    // controlled binding that stores what is typed once it is a number in range.
    let width = RwSignal::new_local(1280.0);
    let typed = Binding::controlled(
        Signal::derive_local(move || format!("{:.0}", width.get())),
        move |text: String| match text.trim().parse::<f64>() {
            Ok(value) if (320.0..=1920.0).contains(&value) => width.set(value),
            _ => {}
        },
    );

    view! {
        column(class = "viewport") {
            text(class = "viewport__title") {"Preview width"}
            row(class = "viewport__controls") {
                Slider(value = width, min = 320.0, max = 1920.0, step = 16.0, label = "Width")
                InputGroup(class = "viewport__number") {
                    InputGroupInput(value = typed, a11y:label = "Preview width in pixels")
                    InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                        InputGroupText {"px"}
                    }
                }
            }
            row(class = "viewport__presets") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| width.set(390.0)
                ) {"Phone"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| width.set(820.0)
                ) {"Tablet"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| width.set(1440.0)
                ) {"Desktop"}
            }
        }
    }
}
