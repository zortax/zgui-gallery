use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{ENGINE, PROJECT};
use super::layout_menu::LayoutMenuProps;
use super::window_menu::WindowMenuProps;
use super::workspace::Workspace;

/// The project, the Layout and Window menus, Play or Stop, and Reset layout. A row of fixed
/// height: nothing the dock does reaches it.
#[component]
pub fn Toolbar(ws: Workspace) -> impl IntoView {
    let (dock, studio) = (ws.dock, ws.studio);
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let running = move || studio.running.get();
    let pristine = Signal::derive_local(move || !dock.modified());

    view! {
        row(class = "dockw-toolbar") {
            row(class = "dockw-brand") {
                box(class = "dockw-brand__mark") { Lucide(icon = lucide::SAILBOAT) }
                column(class = "dockw-brand__text") {
                    text(class = "dockw-brand__name") {{PROJECT}}
                    text(class = "dockw-brand__engine") {{ENGINE}}
                }
            }
            Separator(orientation = SeparatorOrientation::Vertical, class = "dockw-toolbar__rule")
            LayoutMenu(ws = ws)
            WindowMenu(ws = ws)
            Separator(orientation = SeparatorOrientation::Vertical, class = "dockw-toolbar__rule")
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                class = "dockw-run",
                a11y:label = move || if running() { "Stop the game" } else { "Play the game" },
                on:click = move |_| studio.set_running(!studio.running.get_untracked())
            ) {
                box(class = "dockw-swap") {
                    row(class = "dockw-swap__face dockw-run__face", attr:data-on = move || on(!running())) {
                        Lucide(icon = lucide::PLAY)
                        text {"Play"}
                    }
                    row(class = "dockw-swap__face dockw-run__face", attr:data-on = move || on(running())) {
                        Lucide(icon = lucide::SQUARE)
                        text {"Stop"}
                    }
                }
            }
            spacer()
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "dockw-reset",
                disabled = pristine,
                on:click = move |_| dock.reset()
            ) {
                Lucide(icon = lucide::ROTATE_CCW)
                "Reset layout"
            }
        }
    }
}
