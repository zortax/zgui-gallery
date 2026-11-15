use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::keys;
use super::side_panel::SidePanelProps;
use super::stage::StageProps;
use super::status_bar::StatusBarProps;
use super::studio::Studio;
use super::timeline::TimelineProps;
use super::tool_rail::ToolRailProps;
use super::toolbar::ToolbarProps;

/// A pixel art editor in the shape of Aseprite: tools down the left, the canvas in the middle,
/// the preview, colours and palette on the right, the layers-by-frames timeline along the
/// bottom and a status line.
#[component]
pub fn PixelStudio() -> impl IntoView {
    install_stylesheet("block-pixel-studio", include_str!("block.css"));
    let root = NodeRef::new();
    // The canvas area is measured, so the sprite can be centred in it and zoomed about it.
    let stage = NodeRef::new();
    let measured = stage.observe_content_size();
    let viewport = Signal::derive_local(move || {
        let size = measured.get();
        let scale = f64::from(stage.scale()).max(0.01);
        (
            f64::from(size.width.0) / scale,
            f64::from(size.height.0) / scale,
        )
    });
    let studio = Studio::new(viewport);
    let fit = RenderEffect::new(move |_| {
        if viewport.get().0 > 1.0 {
            studio.fit_once();
        }
    });

    // The keys reach the editor from anywhere inside it, and from the window while nothing has
    // focus.
    let shortcut = StoredValue::new_local(None);
    let register = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(move || {
        drop(register);
        drop(fit);
        studio.play.handle.set_value(None);
    });

    view! {
        column(
            node_ref = root,
            class = "ps",
            on:key_down = move |ev| keys::key_down(studio, stage, ev),
            on:key_up = move |ev| keys::key_up(studio, ev)
        ) {
            Toolbar(studio = studio)
            row(class = "ps__body") {
                ToolRail(studio = studio)
                Stage(studio = studio, node = stage)
                SidePanel(studio = studio)
            }
            Timeline(studio = studio)
            StatusBar(studio = studio)
        }
    }
}
