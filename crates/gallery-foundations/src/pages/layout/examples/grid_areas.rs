use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Three arrangements of the same five children: only the template changes.
const LAYOUTS: &[(&str, &str, &str)] = &[
    (
        "Sidebar left",
        "220px 1fr",
        "\"head head\" \"side main\" \"side foot\"",
    ),
    (
        "Sidebar right",
        "1fr 200px",
        "\"head head\" \"main side\" \"foot side\"",
    ),
    (
        "Holy grail",
        "160px 1fr 160px",
        "\"head head head\" \"side main aside\" \"foot foot foot\"",
    ),
];

#[component]
pub fn GridAreas() -> impl IntoView {
    install_stylesheet("example-layout-grid-areas", include_str!("grid_areas.css"));
    let chosen = RwSignal::new_local(vec![LAYOUTS[0].0.to_owned()]);
    let layout = move || {
        let name = chosen.with(|v| v.first().cloned()).unwrap_or_default();
        LAYOUTS
            .iter()
            .find(|(label, _, _)| *label == name)
            .copied()
            .unwrap_or(LAYOUTS[0])
    };

    view! {
        column(class = "areas-demo") {
            ToggleGroup(
                value = chosen,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                label = "Layout"
            ) {
                {LAYOUTS
                    .iter()
                    .map(|(label, _, _)| {
                        view! { ToggleGroupItem(value = *label) {{*label}} }.into_view()
                    })
                    .collect::<Vec<_>>()}
            }
            box(
                class = "areas",
                style:grid-template-columns = move || Some(layout().1.to_owned()),
                style:grid-template-areas = move || Some(layout().2.to_owned())
            ) {
                box(class = "areas__cell areas__head") {"head"}
                box(class = "areas__cell areas__side") {"side"}
                box(class = "areas__cell areas__main") {"main"}
                if move || layout().0 == "Holy grail" {
                    box(class = "areas__cell areas__aside") {"aside"}
                } else {}
                box(class = "areas__cell areas__foot") {"foot"}
            }
        }
    }
}
