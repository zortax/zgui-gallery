use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui_primitives::prelude::*;

use super::app_view::AppViewProps;
use super::apps::App;
use super::desktop::Desktop;
use super::geometry::Rect;
use super::resize_handles::ResizeHandlesProps;
use super::title_bar::TitleBarProps;

/// An open window: the positioned box, the frame with the title bar and the application,
/// the resize handles, and the layer that takes the pointer in the overview.
#[component]
pub fn OpenWindow(desktop: Desktop, app: App) -> impl IntoView {
    let window = desktop.window(app);
    let presence = use_presence();
    let rect = move || window.rect(desktop.size());
    let px = move |pick: fn(Rect) -> f32| move || Some(format!("{}px", pick(rect())));
    let transform = move || {
        let (x, y, scale) = desktop.transform(app);
        Some(format!("translate({x:.1}px, {y:.1}px) scale({scale:.4})"))
    };
    let scale = move || Some(format!("{:.4}", desktop.transform(app).2));
    let flag = |on: bool| Some(on.to_string());

    // A window that has just opened takes the keyboard once it exists.
    let claim = RenderEffect::new(move |_| {
        if window.frame.get().is_some() && desktop.claim_keyboard(app) {
            window.focus_keyboard();
        }
    });
    on_cleanup_local(move || drop(claim));

    view! {
        box(
            class = "de-win",
            style:left = px(|r| r.x),
            style:top = px(|r| r.y),
            style:width = px(|r| r.w),
            style:height = px(|r| r.h),
            style:z-index = move || Some(desktop.z(app).to_string()),
            style:transform = transform,
            var:--de-scale = scale,
            attr:data-app = app.id(),
            attr:data-state = move || Some(desktop.state(app).to_owned()),
            attr:data-glide = move || flag(window.glide.get()),
            attr:data-layout = move || Some(window.layout.get().id().to_owned()),
            attr:data-focused = move || flag(desktop.focused() == Some(app)),
            attr:data-hovered = move || flag(desktop.hovered.get() == Some(app)),
            // Any press inside a window raises it, before the press reaches what it landed on.
            on:pointer_down:capture = move |_| {
                if !desktop.overview.get_untracked() {
                    desktop.focus(app, false);
                }
            }
        ) {
            column(
                node_ref = window.frame,
                class = "de-win__frame",
                tabindex = Focus::Programmatic,
                attr:data-presence = move || presence.map(|p| p.state_name().to_owned()),
                a11y:role = {Role::Dialog},
                a11y:label = move || window.title.get()
            ) {
                TitleBar(desktop = desktop, app = app)
                box(class = "de-win__body") {
                    AppView(desktop = desktop, app = app)
                }
            }
            ResizeHandles(desktop = desktop, app = app)
            // In the overview the window's content is out of reach: this layer takes the
            // pointer instead, to highlight the window and to pick it.
            box(
                class = "de-win__shield",
                a11y:role = {Role::Button},
                a11y:label = move || format!("Show {}", window.title.get()),
                on:click = move |_| desktop.pick(app),
                on:pointer_enter = move |_| desktop.hovered.set(Some(app)),
                on:pointer_leave = move |_| {
                    if desktop.hovered.get_untracked() == Some(app) {
                        desktop.hovered.set(None);
                    }
                }
            )
        }
    }
}
