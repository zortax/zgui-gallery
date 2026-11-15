use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("rows.css");

#[component]
pub fn SliderUncontrolled() -> impl IntoView {
    install_stylesheet("example-slider-rows", CSS);
    let seen = RwSignal::new_local(None::<f64>);
    let shown = move || {
        seen.get()
            .map_or("—".to_owned(), |speed| format!("{speed:.2}×"))
    };

    view! {
        column(class = "slider-row") {
            row(class = "slider-row__head") {
                text {"Playback speed"}
                text(class = "slider-row__value") {
                    "on_change "
                    {shown}
                }
            }
            // The slider owns its value from default_value; on_change observes every move.
            Slider(
                default_value = 1.0,
                min = 0.5,
                max = 2.0,
                step = 0.25,
                label = "Playback speed",
                on_change = UnsyncCallback::new(move |speed: f64| seen.set(Some(speed)))
            )
        }
    }
}
