use gallery_kit::icons::LucideProps;
use zgui::prelude::*;
use zgui::{component, view};

/// The heading of a resource card: what it shows, and its headline number.
#[component]
pub fn CardHead(
    icon: &'static str,
    title: &'static str,
    caption: &'static str,
    /// The live headline number, already formatted.
    figure: Signal<String, LocalStorage>,
    figure_label: &'static str,
) -> impl IntoView {
    view! {
        row(class = "sysmon-card__head") {
            box(class = "sysmon-card__icon") { Lucide(icon = icon) }
            column(class = "sysmon-card__titles") {
                text(class = "sysmon-card__title") {{title}}
                text(class = "sysmon-card__caption") {{caption}}
            }
            column(class = "sysmon-card__figure") {
                text(class = "sysmon-card__number sysmon-num") {{move || figure.get()}}
                text(class = "sysmon-card__figure-label") {{figure_label}}
            }
        }
    }
}
