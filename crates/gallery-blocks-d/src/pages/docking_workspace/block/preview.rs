use zgui::prelude::*;
use zgui::{component, view};

use super::panel_bar::PanelBarProps;
use super::stage::StageProps;
use super::workspace::Workspace;

/// The game as it runs. While it is stopped the last frame stays, dimmed, and the state beside
/// the frame rate says so in the same slot.
#[component]
pub fn Preview(ws: Workspace) -> impl IntoView {
    let studio = ws.studio;
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let fps = move || format!("{:.1} fps", studio.stats.with(|s| s.fps));

    view! {
        column(class = "dockw-pane") {
            PanelBar(title = "Game view") {
                row(class = "dockw-play-state") {
                    box(class = "dockw-play-state__dot", attr:data-on = move || on(studio.running.get()))
                    box(class = "dockw-swap") {
                        text(class = "dockw-swap__face", attr:data-on = move || on(studio.running.get())) {"Running"}
                        text(class = "dockw-swap__face", attr:data-on = move || on(!studio.running.get())) {"Stopped"}
                    }
                }
                text(class = "dockw-play-state__fps") {{fps}}
            }
            Stage(ws = ws, editing = false)
        }
    }
}
