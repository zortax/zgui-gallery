use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::histogram::HistogramProps;
use super::panel_section::{Panel, PanelSectionProps};
use super::param::Param;
use super::slider_row::SliderRowProps;
use super::tone_curve::ToneCurveProps;

/// The right-hand panel: the histogram on top, and the develop panels under it in a region
/// that scrolls. Panels open and close, so the region's length changes; it keeps its
/// scrollbar gutter at all times so the sliders never change width.
#[component]
pub fn Inspector(room: Darkroom) -> impl IntoView {
    let rows = move |params: &'static [Param]| {
        params
            .iter()
            .map(|&param| view! { SliderRow(room = room, param = param) }.into_view())
            .collect::<Vec<_>>()
    };
    view! {
        column(class = "pd-inspector") {
            Histogram(room = room)
            column(class = "pd-inspector__scroll") {
                PanelSection(room = room, panel = Panel::Basic) {
                    {rows(Panel::Basic.params())}
                }
                PanelSection(room = room, panel = Panel::ToneCurve) {
                    ToneCurve(room = room)
                }
                PanelSection(room = room, panel = Panel::Color) {
                    {rows(Panel::Color.params())}
                }
                PanelSection(room = room, panel = Panel::Detail, default_open = false) {
                    {rows(Panel::Detail.params())}
                }
            }
        }
    }
}
