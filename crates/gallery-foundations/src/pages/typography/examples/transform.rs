use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn TextControls() -> impl IntoView {
    install_stylesheet(
        "example-typography-transform",
        include_str!("transform.css"),
    );
    let case = RwSignal::new_local(vec!["none".to_owned()]);
    let tracking = RwSignal::new_local(0.0);
    let leading = RwSignal::new_local(1.5);
    let align = RwSignal::new_local(vec!["start".to_owned()]);
    let first =
        |values: RwSignal<Vec<String>, LocalStorage>| move || values.with(|v| v.first().cloned());

    view! {
        row(class = "controls") {
            column(class = "controls__panel") {
                text(class = "controls__label") {"text-transform"}
                ToggleGroup(
                    value = case,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Case"
                ) {
                    ToggleGroupItem(value = "none") {"none"}
                    ToggleGroupItem(value = "uppercase") {"AB"}
                    ToggleGroupItem(value = "lowercase") {"ab"}
                    ToggleGroupItem(value = "capitalize") {"Ab"}
                }
                text(class = "controls__label") {
                    {move || format!("letter-spacing: {:.2}em", tracking.get())}
                }
                Slider(
                    value = tracking,
                    min = -0.05,
                    max = 0.3,
                    step = 0.01,
                    label = "Letter spacing"
                )
                text(class = "controls__label") {
                    {move || format!("line-height: {:.2}", leading.get())}
                }
                Slider(value = leading, min = 1.0, max = 2.4, step = 0.05, label = "Line height")
                text(class = "controls__label") {"text-align"}
                ToggleGroup(
                    value = align,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Alignment"
                ) {
                    ToggleGroupItem(value = "start") {"start"}
                    ToggleGroupItem(value = "center") {"center"}
                    ToggleGroupItem(value = "end") {"end"}
                    ToggleGroupItem(value = "justify") {"justify"}
                }
            }
            // `text-align` belongs to the block that holds the paragraph, not to an inline run.
            box(
                class = "controls__sample",
                style:text-transform = first(case),
                style:letter-spacing = move || Some(format!("{}em", tracking.get())),
                style:line-height = move || Some(leading.get().to_string()),
                style:text-align = first(align)
            ) {
                "the analytical engine weaves algebraic patterns just as the jacquard loom \
                 weaves flowers and leaves. each change re-shapes only this paragraph."
            }
        }
    }
}
