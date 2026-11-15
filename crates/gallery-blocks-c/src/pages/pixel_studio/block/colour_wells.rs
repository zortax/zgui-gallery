use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::colour_editor::ColourEditorProps;
use super::studio::Studio;
use super::tool_button::ToolButtonProps;

/// The primary colour (left button) over the secondary (right button), their codes, a swap
/// button and a popover that edits the primary colour's palette entry. Closing the editor
/// records the edit as one step of undo.
#[component]
pub fn ColourWells(studio: Studio) -> impl IntoView {
    let css = move |ink: RwSignal<u8, LocalStorage>| move || Some(studio.colour(ink.get()).css());
    let hex = move |ink: RwSignal<u8, LocalStorage>| move || studio.colour(ink.get()).hex();
    let open = RwSignal::new_local(false);
    let changed = UnsyncCallback::new(move |now: bool| {
        open.set(now);
        if !now {
            studio.commit();
        }
    });

    view! {
        column(class = "ps-section ps-colours") {
            row(class = "ps-colours__body") {
                stack(class = "ps-wells", a11y:hidden = true) {
                    box(class = "ps-well ps-well--secondary", style:background-color = css(studio.secondary))
                    box(class = "ps-well ps-well--primary", style:background-color = css(studio.primary))
                }
                column(class = "ps-colours__codes") {
                    row(class = "ps-colours__code") {
                        text(class = "ps-colours__role") {"Primary"}
                        text(class = "ps-colours__hex ps-colours__hex--primary") {{hex(studio.primary)}}
                    }
                    row(class = "ps-colours__code") {
                        text(class = "ps-colours__role") {"Secondary"}
                        text(class = "ps-colours__hex") {{hex(studio.secondary)}}
                    }
                }
                ToolButton(
                    icon = lucide::ARROW_LEFT_RIGHT,
                    label = "Swap colours",
                    keys = "X",
                    class = "ps-colours__swap",
                    on:click = move |_| studio.swap_colours()
                )
                Popover(on_open_change = changed) {
                    PopoverTrigger(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "ps-colours__edit",
                        a11y:label = "Edit the primary colour"
                    ) {
                        Lucide(icon = lucide::PALETTE, size = IconSize::Sm)
                    }
                    PopoverContent(
                        placement = Placement::new(Side::Left, Align::Start),
                        offset = 8.0,
                        class = "ps-editor"
                    ) {
                        ColourEditor(studio = studio, open = open.read_only())
                    }
                }
            }
        }
    }
}
