use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::{BRANCH, ENGINE, Level, problems};
use super::panel::PanelId;
use super::presets::Preset;
use super::workspace::Workspace;

/// The branch, the problem counts and the play state on the left; on the right, in slots of
/// fixed width, how many panels float or have windows, the focused panel and the layout.
///
/// Every name that changes is one face of a stacked cell holding all of its names, so the cell
/// is as wide as the longest of them and nothing beside it moves when the focus moves.
#[component]
pub fn StatusBar(ws: Workspace) -> impl IntoView {
    let (dock, studio) = (ws.dock, ws.studio);
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let focus_icon = Signal::derive_local(move || {
        dock.focused
            .get()
            .map_or(lucide::SQUARE_DASHED, |p| p.icon())
    });
    let focus_names = PanelId::ALL
        .into_iter()
        .map(|panel| {
            let shown = move || on(dock.focused.get() == Some(panel));
            view! { text(class = "dockw-swap__face", attr:data-on = shown) {{panel.title()}} }
                .into_view()
        })
        .collect::<Vec<_>>();
    let layout_names = Preset::ALL
        .into_iter()
        .map(|preset| {
            let shown = move || on(dock.preset.get() == preset);
            view! { text(class = "dockw-swap__face", attr:data-on = shown) {{preset.name()}} }
                .into_view()
        })
        .collect::<Vec<_>>();
    let away = move || {
        dock.layout.with(|l| {
            let floating: usize = l.floats.iter().map(|f| f.stack.tabs.len()).sum();
            format!("{floating} floating · {} in windows", l.popped.len())
        })
    };

    view! {
        row(class = "dockw-status", a11y:role = {Role::Status}) {
            row(class = "dockw-status__items") {
                row(class = "dockw-status__item") {
                    Lucide(icon = lucide::GIT_BRANCH, size = IconSize::Sm)
                    text {{BRANCH}}
                }
                row(class = "dockw-status__item dockw-status__problems") {
                    Lucide(icon = lucide::CIRCLE_X, size = IconSize::Sm, class = "dockw-status__error")
                    text {{problems(Level::Error).to_string()}}
                    Lucide(icon = lucide::TRIANGLE_ALERT, size = IconSize::Sm, class = "dockw-status__warn")
                    text {{problems(Level::Warn).to_string()}}
                }
                row(class = "dockw-status__item") {
                    box(class = "dockw-swap") {
                        text(class = "dockw-swap__face", attr:data-on = move || on(studio.running.get())) {"Play mode"}
                        text(class = "dockw-swap__face", attr:data-on = move || on(!studio.running.get())) {"Edit mode"}
                    }
                }
                text(class = "dockw-status__item") {{ENGINE}}
            }
            text(class = "dockw-status__away") {{away}}
            row(class = "dockw-status__slot dockw-status__focus") {
                Lucide(icon = focus_icon, size = IconSize::Sm)
                box(class = "dockw-swap") {{focus_names}}
            }
            row(class = "dockw-status__slot dockw-status__layout") {
                Lucide(icon = lucide::LAYOUT_TEMPLATE, size = IconSize::Sm)
                box(class = "dockw-swap") {{layout_names}}
                text(class = "dockw-status__modified", attr:data-on = move || on(dock.modified())) {"modified"}
            }
        }
    }
}
