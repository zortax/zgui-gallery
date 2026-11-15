use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::desktop::Desktop;
use super::dock_layout::{self, DockItem};

/// One icon in the dock, with its running dot and its name above it on hover.
///
/// Three boxes carry three motions that never fight: the item keeps its slot, the lift scales
/// and raises the icon by the pointer's distance, and the inner box bounces while the
/// application starts. The window opens when the bounce ends.
#[component]
pub fn DockItemView(desktop: Desktop, item: DockItem, index: usize) -> impl IntoView {
    let (name, icon, id) = match item {
        DockItem::Open(app) => (app.name(), app.icon(), app.id()),
        DockItem::Trash => ("Trash", lucide::TRASH_2, "trash"),
        DockItem::Overview => ("Activities Overview", lucide::GRID_3X3, "overview"),
    };
    let centre = dock_layout::centre(index);
    let lift = move || {
        let pointer = desktop
            .dock_pointer
            .get()
            .filter(|_| desktop.prefs.magnify.get())?;
        let scale = dock_layout::magnification((pointer - centre).abs());
        let rise = (scale - 1.0) * 14.0;
        Some(format!("translateY(-{rise:.2}px) scale({scale:.3})"))
    };
    let running = move || match item {
        DockItem::Open(app) => desktop.window(app).open.get(),
        DockItem::Overview => desktop.overview.get(),
        DockItem::Trash => false,
    };
    let launching = move || match item {
        DockItem::Open(app) => desktop.launching.with(|l| l.contains(&app)),
        _ => false,
    };
    let finished = move |ev: &mut EventCx<'_, events::AnimationEnd>| {
        if let DockItem::Open(app) = item
            && ev.name.as_str() == "de-bounce"
        {
            desktop.finish_launch(app);
        }
    };

    view! {
        control(
            class = "de-dock__item",
            tabindex = Focus::Sequential,
            attr:data-running = move || Some(running().to_string()),
            a11y:role = {Role::Button},
            a11y:label = name,
            on:click = move |_| desktop.activate(item)
        ) {
            box(class = "de-dock__lift", style:transform = lift) {
                box(
                    class = "de-dock__bounce",
                    attr:data-launching = move || Some(launching().to_string()),
                    on:animation_end = finished
                ) {
                    box(class = "de-dock__tile", attr:data-app = id) {
                        Lucide(icon = icon)
                    }
                }
            }
            box(class = "de-dock__dot", a11y:hidden = true)
            box(class = "de-dock__tip", a11y:hidden = true) {
                box(class = "de-dock__tip-pill") { text {{name}} }
            }
        }
    }
}
