use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn FlexPlayground() -> impl IntoView {
    install_stylesheet("example-layout-flexbox", include_str!("flexbox.css"));
    let direction = RwSignal::new_local(vec!["row".to_owned()]);
    let justify = RwSignal::new_local(vec!["flex-start".to_owned()]);
    let align = RwSignal::new_local(vec!["stretch".to_owned()]);
    let wrap = RwSignal::new_local(false);
    let count = RwSignal::new_local(5.0);
    let flex_wrap = move || Some(if wrap.get() { "wrap" } else { "nowrap" }.to_owned());
    let items = move || (1..=count.get() as usize).collect::<Vec<_>>();
    let pick =
        |values: RwSignal<Vec<String>, LocalStorage>| move || values.with(|v| v.first().cloned());

    view! {
        column(class = "flexplay") {
            box(class = "flexplay__controls") {
                text(class = "flexplay__label") {"flex-direction"}
                ToggleGroup(
                    value = direction,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Direction"
                ) {
                    ToggleGroupItem(value = "row") {"row"}
                    ToggleGroupItem(value = "column") {"column"}
                }
                text(class = "flexplay__label") {"justify-content"}
                ToggleGroup(
                    value = justify,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Justify content"
                ) {
                    ToggleGroupItem(value = "flex-start") {"start"}
                    ToggleGroupItem(value = "center") {"center"}
                    ToggleGroupItem(value = "flex-end") {"end"}
                    ToggleGroupItem(value = "space-between") {"between"}
                    ToggleGroupItem(value = "space-evenly") {"evenly"}
                }
                text(class = "flexplay__label") {"align-items"}
                ToggleGroup(
                    value = align,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Align items"
                ) {
                    ToggleGroupItem(value = "stretch") {"stretch"}
                    ToggleGroupItem(value = "flex-start") {"start"}
                    ToggleGroupItem(value = "center") {"center"}
                    ToggleGroupItem(value = "flex-end") {"end"}
                    ToggleGroupItem(value = "baseline") {"baseline"}
                }
                text(class = "flexplay__label") {"flex-wrap"}
                row(class = "flexplay__inline") {
                    Switch(checked = wrap, a11y:label = "Wrap")
                    text {{move || if wrap.get() { "wrap" } else { "nowrap" }}}
                }
                text(class = "flexplay__label") {"items"}
                Slider(value = count, min = 1.0, max = 12.0, label = "Items")
            }
            box(
                class = "flexplay__stage",
                style:flex-direction = pick(direction),
                style:justify-content = pick(justify),
                style:align-items = pick(align),
                style:flex-wrap = flex_wrap
            ) {
                for n in move || items(), key = |n: &usize| *n {
                    box(class = "flexplay__item", attr:data-size = Some((n % 3).to_string())) {
                        {n.to_string()}
                    }
                }
            }
        }
    }
}
