use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[component]
pub fn ScrollAreaBoth() -> impl IntoView {
    install_stylesheet("example-scroll-area-both", include_str!("both.css"));
    let header = std::iter::once("Store").chain(MONTHS).map(|name| {
        view! { text(class = "scroll-both__cell scroll-both__head") {{name}} }.into_view()
    });
    let cells = (1..=30).flat_map(|store| {
        let name = format!("#{store:03}");
        std::iter::once(name).chain((0..12).map(move |month| {
            let sales = (store * 7919 + month * 104_729) % 90_000 + 10_000;
            format!("${},{:03}", sales / 1000, sales % 1000)
        }))
    });
    let cells =
        cells.map(|value| view! { text(class = "scroll-both__cell") {{value}} }.into_view());

    view! {
        ScrollArea(
            orientation = Orientation::Both,
            label = "Monthly sales",
            class = "scroll-both"
        ) {
            box(class = "scroll-both__grid") {
                {header.collect::<Vec<_>>()}
                {cells.collect::<Vec<_>>()}
            }
        }
    }
}
