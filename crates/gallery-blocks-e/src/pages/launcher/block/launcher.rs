use core::time::Duration;

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::view::time::IntervalHandle;
use zgui::{component, view};

use super::desktop_hint::DesktopHintProps;
use super::hud::HudLayerProps;
use super::state::Runner;
use super::top_bar::TopBarProps;
use super::wallpaper::WallpaperProps;
use super::window::LauncherWindowProps;

/// A desktop with its launcher up: a floating window that searches apps, commands, files and
/// links, works out sums and conversions, finds emoji and keeps the clipboard history.
#[component]
pub fn Launcher() -> impl IntoView {
    install_stylesheet("block-launcher", include_str!("block.css"));
    let runner = Runner::new();

    // The panel's clock moves once a second: periodic behaviour, so a timer, kept for the
    // component's lifetime because dropping the handle stops it.
    let clock = StoredValue::new_local(None::<IntervalHandle>);
    clock.set_value(Some(set_interval(Duration::from_secs(1), move || {
        runner.tick()
    })));

    // Ctrl+Space brings the window back while it is away, also before anything in the window
    // has focus: a window shortcut routes unfocused keys to the root. The guard is renewed
    // whenever the root is bound, and dropped with the component.
    let shortcut = StoredValue::new_local(None::<WindowShortcut>);
    let register = RenderEffect::new(move |_| {
        if runner.root.get().is_some() {
            shortcut.set_value(runner.root.window_shortcut());
        }
    });
    on_cleanup_local(move || drop(register));

    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if ev.modifiers.control() && ev.key.inserted_text() == Some(" ") {
            runner.toggle();
            ev.prevent_default();
            ev.stop_propagation();
        }
    };

    view! {
        box(
            class = "launcher",
            node_ref = runner.root,
            tabindex = Focus::Programmatic,
            on:key_down = on_key
        ) {
            Wallpaper(runner = runner)
            TopBar(runner = runner)
            DesktopHint(runner = runner)
            HudLayer(runner = runner)
            LauncherWindow(runner = runner)
        }
    }
}
