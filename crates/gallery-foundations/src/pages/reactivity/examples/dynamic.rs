use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn DynamicViews() -> impl IntoView {
    install_stylesheet("example-reactivity-dynamic", include_str!("dynamic.css"));
    let shown = RwSignal::new_local(vec!["grid".to_owned()]);

    view! {
        column(class = "dynamic") {
            ToggleGroup(value = shown, variant = ToggleVariant::Outline, label = "Layout") {
                ToggleGroupItem(value = "grid", label = "Grid") {
                    Lucide(icon = lucide::LAYOUT_GRID)
                }
                ToggleGroupItem(value = "list", label = "List") {
                    Lucide(icon = lucide::LIST)
                }
                ToggleGroupItem(value = "chart", label = "Chart") {
                    Lucide(icon = lucide::CHART_BAR)
                }
            }
            box(class = "dynamic__stage") {
                // More than two branches of different types: `Dynamic` swaps the whole subtree.
                {Dynamic::new(move || {
                    match shown.get().first().map(String::as_str) {
                        Some("list") => AnyView::new(view! { ListView() }),
                        Some("chart") => AnyView::new(view! { ChartView() }),
                        _ => AnyView::new(view! { GridView() }),
                    }
                })}
            }
        }
    }
}

const ITEMS: &[(&str, u32)] = &[("North", 42), ("East", 67), ("South", 28), ("West", 85)];

#[component]
fn GridView() -> impl IntoView {
    view! {
        box(class = "dynamic__grid") {
            {ITEMS
                .iter()
                .map(|(name, value)| view! {
                    column(class = "dynamic__tile") {
                        text(class = "dynamic__value") {{value.to_string()}}
                        text(class = "dynamic__name") {{*name}}
                    }
                }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}

#[component]
fn ListView() -> impl IntoView {
    view! {
        column(class = "dynamic__list") {
            {ITEMS
                .iter()
                .map(|(name, value)| view! {
                    row(class = "dynamic__line") {
                        text {{*name}}
                        spacer()
                        text(class = "dynamic__value-sm") {{value.to_string()}}
                    }
                }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}

#[component]
fn ChartView() -> impl IntoView {
    view! {
        row(class = "dynamic__chart") {
            {ITEMS
                .iter()
                .map(|(name, value)| view! {
                    column(class = "dynamic__bar-cell") {
                        box(class = "dynamic__bar", style:height = Some(format!("{value}%")))
                        text(class = "dynamic__name") {{*name}}
                    }
                }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}
