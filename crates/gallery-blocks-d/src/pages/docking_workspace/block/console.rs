use gallery_kit::icons::{LucideProps, lucide};
use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::panel_bar::PanelBarProps;
use super::studio::LogLine;
use super::workspace::Workspace;

/// The engine's log. New lines arrive while the game runs; with Follow on, the list keeps the
/// newest line in view. The list keeps its scrollbar's room at all times, so a line that makes
/// it overflow does not narrow every other one.
#[component]
pub fn Console(ws: Workspace) -> impl IntoView {
    let studio = ws.studio;
    let port = NodeRef::new();
    let follow = studio.follow;
    let count = move || format!("{} lines", studio.log.with(Vec::len));

    // Following: once the new line is laid out, scroll to the end.
    let tail = RenderEffect::new(move |_| {
        studio.log.with(Vec::len);
        if follow.get() {
            port.scroll_to(
                ScrollTarget::Offset(Point::new(DevicePx(0.0), DevicePx(1.0e9))),
                ScrollBehavior::Instant,
            );
        }
    });
    on_cleanup_local(move || drop(tail));

    view! {
        column(class = "dockw-pane") {
            PanelBar(title = "Output · harbor_run") {
                text(class = "dockw-console__count") {{count}}
                Toggle(pressed = follow, size = ToggleSize::Sm, class = "dockw-console__follow", label = "Follow the newest line") {
                    Lucide(icon = lucide::ARROW_DOWN_TO_LINE)
                }
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::IconXs, a11y:label = "Clear the console", on:click = move |_| studio.log.update(Vec::clear)) {
                    Lucide(icon = lucide::TRASH_2)
                }
            }
            box(node_ref = port, class = "dockw-console") {
                for line in move || studio.log.get(), key = |line: &LogLine| line.id {
                    row(class = "dockw-log", attr:data-level = line.level.key()) {
                        text(class = "dockw-log__time") {{line.time.clone()}}
                        text(class = "dockw-log__level") {{line.level.key()}}
                        text(class = "dockw-log__source") {{line.source}}
                        text(class = "dockw-log__text") {{line.text.clone()}}
                    }
                }
            }
        }
    }
}
