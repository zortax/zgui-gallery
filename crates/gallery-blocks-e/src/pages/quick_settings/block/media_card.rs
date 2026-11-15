use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::album_art::AlbumArtProps;
use super::data::PLAYER_APP;
use super::media::clock;
use super::shell::Shell;

/// The player that is playing: cover, title and artist, previous, play or pause, next, and how
/// far through the track it is.
///
/// Play and Pause share one slot, and both times have a fixed width in tabular figures, so the
/// card is the same at 0:09 as at 10:09.
#[component]
pub fn MediaCard(shell: Shell) -> impl IntoView {
    let media = shell.media;
    let playing = move || media.playing.get();
    let progress = Signal::derive_local(move || Some(media.progress()));

    view! {
        column(class = "qs-media", a11y:role = {Role::Group}, a11y:label = "Media") {
            row(class = "qs-media__top") {
                AlbumArt(shell = shell)
                column(class = "qs-media__text") {
                    row(class = "qs-media__app") {
                        Lucide(icon = lucide::MUSIC, size = IconSize::Sm)
                        text {{PLAYER_APP}}
                    }
                    text(class = "qs-media__title") {{move || media.current().title}}
                    text(class = "qs-media__artist") {{move || media.current().artist}}
                }
                row(class = "qs-media__transport") {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "qs-media__skip",
                        a11y:label = "Previous track",
                        on:click = move |_| media.previous()
                    ) {
                        Lucide(icon = lucide::SKIP_BACK)
                    }
                    Button(
                        variant = ButtonVariant::Secondary,
                        size = ButtonSize::Icon,
                        class = "qs-round qs-media__play",
                        attr:data-playing = move || Some(playing().to_string()),
                        a11y:label = move || if playing() { "Pause".to_owned() } else { "Play".to_owned() },
                        on:click = move |_| media.toggle()
                    ) {
                        stack(class = "qs-media__play-slot") {
                            box(class = "qs-media__glyph qs-media__glyph--pause") { Lucide(icon = lucide::PAUSE) }
                            box(class = "qs-media__glyph qs-media__glyph--play") { Lucide(icon = lucide::PLAY) }
                        }
                    }
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "qs-media__skip",
                        a11y:label = "Next track",
                        on:click = move |_| media.next()
                    ) {
                        Lucide(icon = lucide::SKIP_FORWARD)
                    }
                }
            }
            row(class = "qs-media__progress") {
                text(class = "qs-media__time") {{move || clock(media.position.get())}}
                Progress(value = progress, label = "Track position", class = "qs-media__bar")
                text(class = "qs-media__time qs-media__time--total") {{move || clock(media.current().length)}}
            }
        }
    }
}
