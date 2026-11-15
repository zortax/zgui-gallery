use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The slider draws `.zui-slider__track`, `.zui-slider__range` and `.zui-slider__thumb`;
/// a class on the slider reaches all three.
const CSS: &str = include_str!("styled.css");

#[component]
pub fn SliderStyled() -> impl IntoView {
    install_stylesheet("example-slider-styled", CSS);

    view! {
        column(class = "doc-stack slider-styles") {
            Slider(class = "slider-thick", default_value = 64.0, label = "Thick")
            Slider(class = "slider-gradient", default_value = 40.0, label = "Gradient")
            Slider(class = "slider-square", default_value = 75.0, label = "Square thumb")
        }
    }
}
