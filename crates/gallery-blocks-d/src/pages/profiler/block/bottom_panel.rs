use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::capture::capture;
use super::flame_graph::FlameGraphProps;
use super::session::Session;
use super::span_details::SpanDetailsProps;
use super::stats_table::StatsTableProps;

/// The panel under the timeline: statistics, the flame graph and the selected span.
///
/// The three panels are mounted all the time and share one grid cell, so switching tabs
/// cross-fades between panes of the same size, and each keeps its scroll position.
#[component]
pub fn BottomPanel(session: Session) -> impl IntoView {
    let scope = move || {
        let (first, last) = session.scope.get();
        if (first, last) == (0, capture().frames.len() - 1) {
            "Whole capture".to_owned()
        } else if first == last {
            format!("Frame {first}")
        } else {
            format!("Frames {first}–{last}")
        }
    };

    view! {
        Tabs(value = session.tab, class = "prof-bottom", label = "Analysis") {
            row(class = "prof-bottom__head") {
                TabsList(variant = TabsListVariant::Line, class = "prof-bottom__tabs") {
                    TabsTrigger(value = "stats", class = "prof-tab--stats") {
                        Lucide(icon = lucide::LIST_ORDERED)
                        "Statistics"
                    }
                    TabsTrigger(value = "flame", class = "prof-tab--flame") {
                        Lucide(icon = lucide::FLAME)
                        "Flame graph"
                    }
                    TabsTrigger(value = "span", class = "prof-tab--span") {
                        Lucide(icon = lucide::CROSSHAIR)
                        "Span"
                    }
                }
                spacer()
                row(class = "prof-bottom__scope") {
                    Lucide(icon = lucide::CHART_COLUMN)
                    text(class = "prof-bottom__scope-text") {{move || scope()}}
                }
            }
            box(class = "prof-bottom__views") {
                TabsContent(value = "stats", keep_mounted = true, class = "prof-view") {
                    StatsTable(session = session)
                }
                TabsContent(value = "flame", keep_mounted = true, class = "prof-view") {
                    FlameGraph(session = session)
                }
                TabsContent(value = "span", keep_mounted = true, class = "prof-view") {
                    SpanDetails(session = session)
                }
            }
        }
    }
}
