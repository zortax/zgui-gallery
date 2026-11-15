//! The Kitchen Sink page: many components at once, for judging a theme at a glance.

mod code;
pub(crate) mod data;
pub(crate) mod display;
pub(crate) mod forms;
pub(crate) mod overlays;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use code::CodeTileProps;
use data::{ChartTileProps, InvoicesTileProps, StatsRowProps, TeamTileProps};
use display::{AlertsTileProps, BadgesTileProps, ButtonsTileProps, ProgressTileProps};
use forms::{CalendarTileProps, ChoicesTileProps, SettingsTileProps, SignInTileProps};
use overlays::{AccordionTileProps, OverlaysTileProps};

/// The name the page sheet is installed under.
const SHEET: &str = "gallery-tools-sink";

/// Installs the sheet the tiles are drawn with. The theme builder shows the same tiles.
pub(crate) fn install_sink_sheet() {
    install_stylesheet(SHEET, include_str!("sink.css"));
}

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    install_sink_sheet();
    view! {
        DocPage(
            title = "Kitchen Sink",
            lead = "Many components on one page, for checking a theme at a glance.",
            trail = vec!["Tools"],
            wide = true
        ) {
            column(class = "sink") {
                StatsRow()
                OverlaysTile()
                box(class = "sink__grid") {
                    column(class = "sink__col") {
                        SignInTile()
                        ButtonsTile()
                        BadgesTile()
                        AlertsTile()
                    }
                    column(class = "sink__col") {
                        SettingsTile()
                        ChartTile()
                        InvoicesTile()
                        ProgressTile()
                    }
                    column(class = "sink__col") {
                        CalendarTile()
                        ChoicesTile()
                        TeamTile()
                        AccordionTile()
                    }
                }
                CodeTile()
            }
        }
    }
}
