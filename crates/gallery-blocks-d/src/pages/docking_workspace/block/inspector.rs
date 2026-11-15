use zgui::prelude::*;
use zgui::{component, view};

use super::panel_bar::PanelBarProps;
use super::studio::Stats;
use super::workspace::Workspace;

/// The running game's numbers, each in a tile of fixed size with a fixed format, and the last
/// frame times as bars. While the game is stopped the numbers stay, dimmed.
#[component]
pub fn Inspector(ws: Workspace) -> impl IntoView {
    let studio = ws.studio;
    let tile = |label: &'static str, unit: &'static str, value: fn(&Stats) -> String| {
        let shown = move || studio.stats.with(value);
        view! {
            column(class = "dockw-stat") {
                text(class = "dockw-stat__label") {{label}}
                row(class = "dockw-stat__line") {
                    text(class = "dockw-stat__value") {{shown}}
                    text(class = "dockw-stat__unit") {{unit}}
                }
            }
        }
        .into_view()
    };
    let bars = (0..32)
        .map(|i| {
            let height = move || {
                studio.stats.with(|s| {
                    s.history
                        .get(i)
                        .map(|ms| format!("{:.1}%", ((ms - 12.0) / 8.0 * 100.0).clamp(4.0, 100.0)))
                })
            };
            view! { box(class = "dockw-spark__bar", style:height = height) }.into_view()
        })
        .collect::<Vec<_>>();
    let stopped = move || (!studio.running.get()).then(|| "true".to_owned());

    view! {
        column(class = "dockw-pane dockw-inspector", attr:data-stopped = stopped) {
            PanelBar(title = "Runtime · harbor_run (debug)")
            box(class = "dockw-stats") {
                {tile("Frame rate", "fps", |s| format!("{:.1}", s.fps))}
                {tile("CPU", "ms", |s| format!("{:.2}", s.cpu_ms))}
                {tile("GPU", "ms", |s| format!("{:.2}", s.gpu_ms))}
                {tile("Draw calls", "", |s| s.draws.to_string())}
                {tile("Entities", "", |s| s.entities.to_string())}
                {tile("Memory", "MB", |s| format!("{:.1}", s.memory_mb))}
            }
            column(class = "dockw-spark") {
                row(class = "dockw-spark__head") {
                    text {"Frame time"}
                    spacer()
                    text(class = "dockw-spark__axis") {"12–20 ms"}
                }
                row(class = "dockw-spark__bars") {{bars}}
            }
        }
    }
}
