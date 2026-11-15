use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::keys;
use super::master_section::MasterSectionProps;
use super::mixer::Mixer;
use super::status_bar::StatusBarProps;
use super::strips_pane::StripsPaneProps;
use super::transport_bar::TransportBarProps;

/// A DAW's mixer window: the transport along the top, the track strips in a region that
/// scrolls sideways, the master pinned on the right, and a status line.
#[component]
pub fn MixingConsole() -> impl IntoView {
    install_stylesheet("block-mixing-console", include_str!("block.css"));
    let mixer = Mixer::new();
    // The meters run from a frame loop that stops by itself when nothing moves. The pending
    // frame is held by the mixer, so it is cancelled when the console goes away.
    mixer.wake();

    // The keys reach the desk from anywhere inside it, and from the window while nothing has
    // focus.
    let root = NodeRef::new();
    let shortcut = StoredValue::new_local(None);
    let register = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(move || drop(register));

    view! {
        column(node_ref = root, class = "mx", on:key_down = move |ev| keys::handle(mixer, ev)) {
            TransportBar(mixer = mixer)
            row(class = "mx__desk") {
                StripsPane(mixer = mixer)
                MasterSection(mixer = mixer)
            }
            StatusBar(mixer = mixer)
        }
    }
}
