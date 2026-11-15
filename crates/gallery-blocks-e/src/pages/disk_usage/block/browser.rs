use zgui::prelude::*;
use zgui::{component, view};

use super::filter_chips::FilterChipsProps;
use super::info_bar::InfoBarProps;
use super::scan_track::ScanTrackProps;
use super::side_pane::SidePaneProps;
use super::stage::StageProps;
use super::toolbar::ToolbarProps;
use super::usage::{Phase, Usage};

/// The main view: the toolbar, the map with its progress track and info bar, and the side
/// pane. It shares one grid cell with the start screen and cross-fades with it.
#[component]
pub fn Browser(usage: Usage) -> impl IntoView {
    let shown = move || (usage.phase.get() != Phase::Choose).then(|| "true".to_owned());

    view! {
        column(class = "dusage-panel dusage-browser", attr:data-shown = shown) {
            Toolbar(usage = usage)
            row(class = "dusage-main") {
                column(class = "dusage-mapcol") {
                    FilterChips(usage = usage)
                    box(class = "dusage-mapwrap") {
                        Stage(usage = usage)
                        ScanTrack(usage = usage)
                    }
                    InfoBar(usage = usage)
                }
                SidePane(usage = usage)
            }
        }
    }
}
