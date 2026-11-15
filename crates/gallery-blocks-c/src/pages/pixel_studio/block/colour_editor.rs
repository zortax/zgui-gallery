use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::channel_row::ChannelRowProps;
use super::rgb::Rgb;
use super::studio::Studio;

/// Edits the palette entry under the primary colour: its hex code, and red, green and blue as
/// sliders. Every pixel that uses the entry changes as it is edited. `PopoverContent` rebuilds
/// this each time it opens, so the entry is the primary colour at that moment. `open` is the
/// popover's state; the edits become one step of undo when it closes.
#[component]
pub fn ColourEditor(studio: Studio, open: ReadSignal<bool, LocalStorage>) -> impl IntoView {
    let ink = studio.primary.get_untracked();
    let rgb = Memo::new(move |_| studio.colour(ink));
    let draft = RwSignal::new_local(String::new());
    let editing = RwSignal::new_local(false);
    let follow = RenderEffect::new(move |_| {
        let hex = rgb.get().hex();
        if !editing.get_untracked() {
            draft.set(hex);
        }
    });
    on_cleanup_local(move || drop(follow));
    let apply = move || {
        match Rgb::parse(&draft.get_untracked()) {
            Some(colour) => studio.set_colour(ink, colour),
            None => draft.set(rgb.get_untracked().hex()),
        }
        // A press outside closes the popover before the field loses focus, so a code applied
        // then comes after the closing step and is recorded on its own.
        if !open.get_untracked() {
            studio.commit();
        }
    };

    view! {
        column(class = "ps-editor__panel") {
            row(class = "ps-editor__head") {
                box(class = "ps-editor__swatch", style:background-color = move || Some(rgb.get().css()))
                column(class = "ps-editor__titles") {
                    text(class = "ps-editor__title") {"Palette entry"}
                    text(class = "ps-editor__meta") {{format!("Index {ink:02} of the palette")}}
                }
            }
            Input(
                value = draft,
                label = "Hex code",
                class = "ps-editor__hex",
                on:focus_in = move |_| editing.set(true),
                on:focus_out = move |_| {
                    apply();
                    editing.set(false);
                },
                on:key_down = move |ev| {
                    if ev.key == Key::Named(NamedKey::Enter) {
                        apply();
                    }
                }
            )
            ChannelRow(studio = studio, ink = ink, rgb = rgb, channel = 0)
            ChannelRow(studio = studio, ink = ink, rgb = rgb, channel = 1)
            ChannelRow(studio = studio, ink = ink, rgb = rgb, channel = 2)
        }
    }
}
