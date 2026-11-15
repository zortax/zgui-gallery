use zgui::prelude::*;
use zgui::{component, view};

use super::apps::{APPS, App};
use super::desktop::Desktop;
use super::mini_window::MiniWindowProps;
use super::picture::PictureProps;

/// One workspace, drawn small: the background and its windows where they are, as small
/// window chrome. Pressing it shows that workspace.
#[component]
pub fn WorkspaceThumb(desktop: Desktop, workspace: usize) -> impl IntoView {
    let windows = move || {
        APPS.into_iter()
            .filter(|&app| {
                let window = desktop.window(app);
                window.open.get() && window.workspace.get() == workspace
            })
            .collect::<Vec<_>>()
    };
    // A window's place as fractions of the desktop, so the thumbnail can be any size.
    let percent = move |app: App, pick: fn((f32, f32, f32, f32)) -> f32| {
        move || {
            let desk = desktop.size();
            let r = desktop.window(app).rect(desk);
            let f = (r.x / desk.0, r.y / desk.1, r.w / desk.0, r.h / desk.1);
            Some(format!("{:.2}%", pick(f) * 100.0))
        }
    };

    view! {
        control(
            class = "de-strip__thumb",
            tabindex = Focus::Sequential,
            attr:data-current = move || Some((desktop.workspace.get() == workspace).to_string()),
            a11y:role = {Role::Button},
            a11y:label = format!("Workspace {}", workspace + 1),
            on:click = move |ev| {
                ev.stop_propagation();
                desktop.show_workspace(workspace);
            }
        ) {
            Picture(index = desktop.prefs.wallpaper, class = "de-strip__picture")
            for app in move || windows(), key = |app: &App| *app {
                box(
                    class = "de-strip__window",
                    style:left = percent(app, |f| f.0),
                    style:top = percent(app, |f| f.1),
                    style:width = percent(app, |f| f.2),
                    style:height = percent(app, |f| f.3),
                    style:z-index = move || Some(desktop.z(app).to_string())
                ) {
                    MiniWindow(app = app)
                }
            }
        }
    }
}
