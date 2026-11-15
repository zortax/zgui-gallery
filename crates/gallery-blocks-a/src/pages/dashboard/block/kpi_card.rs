use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::kpis;

/// One headline number with its change against the previous period.
///
/// The card reads its figures from the period, so switching the period updates the text in
/// place instead of rebuilding the card.
#[component]
pub fn KpiCard(index: usize, #[prop(into)] period: Signal<String, LocalStorage>) -> impl IntoView {
    let kpi = Memo::new(move |_| kpis(&period.get())[index].clone());
    let rising = move || kpi.with(|kpi| kpi.change >= 0.0);
    let good = move || kpi.with(|kpi| (kpi.change >= 0.0) != kpi.lower_is_better);
    let trend_icon = Signal::derive_local(move || {
        if rising() {
            lucide::TRENDING_UP
        } else {
            lucide::TRENDING_DOWN
        }
    });

    view! {
        Card(class = "dash-kpi") {
            row(class = "dash-kpi__top") {
                text(class = "dash-kpi__label") {{move || kpi.with(|kpi| kpi.label)}}
                box(class = "dash-kpi__icon") {
                    Lucide(icon = Signal::derive_local(move || kpi.with(|kpi| kpi.icon)))
                }
            }
            text(class = "dash-kpi__value") {{move || kpi.with(|kpi| kpi.value)}}
            row(class = "dash-kpi__foot") {
                Badge(
                    variant = BadgeVariant::Outline,
                    class = "dash-kpi__trend",
                    attr:data-trend = move || Some(if good() { "good" } else { "bad" }.to_owned())
                ) {
                    Lucide(icon = trend_icon, size = IconSize::Sm)
                    text(class = "dash-kpi__change") {{
                        move || kpi.with(|kpi| format!("{:+.1}%", kpi.change))
                    }}
                }
                text(class = "dash-kpi__compare") {"vs previous period"}
            }
        }
    }
}
