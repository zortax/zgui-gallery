use zgui::prelude::*;
use zgui::{component, view};

use super::data::TRACKS;
use super::shell::Shell;

/// The track's cover: its two colours as a gradient, with a disc. Every cover is mounted in one
/// cell and the current one fades in over the last.
#[component]
pub fn AlbumArt(shell: Shell) -> impl IntoView {
    let covers = TRACKS
        .iter()
        .enumerate()
        .map(|(n, track)| {
            let (from, to) = track.cover;
            view! {
                box(
                    class = "qs-art__cover",
                    style:background-image = Some(format!("linear-gradient(135deg, {from}, {to})")),
                    attr:data-on = move || (shell.media.track.get() == n).then(|| "true".to_owned())
                ) {
                    box(class = "qs-art__disc")
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        stack(class = "qs-art", a11y:hidden = true) {
            {covers}
        }
    }
}
