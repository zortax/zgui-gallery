use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{APP, FILE};
use super::find_field::FindFieldProps;
use super::session::Session;
use super::tool_button::ToolButtonProps;

/// The capture's name, the zoom and slow-frame buttons, and find.
///
/// Every button stays where it is: those that cannot act right now are disabled, never hidden.
#[component]
pub fn Toolbar(session: Session) -> impl IntoView {
    let nothing_picked = Signal::derive_local(move || {
        session.frames.get().is_none()
            && session.selected.get().is_none()
            && session.focus.get().is_none()
    });
    let narrowest = Signal::derive_local(move || session.zoomed_in_fully());
    let widest = Signal::derive_local(move || session.zoomed_out_fully());
    let first_slow = Signal::derive_local(move || session.slow_frame(false).is_none());
    let last_slow = Signal::derive_local(move || session.slow_frame(true).is_none());

    view! {
        row(class = "prof-toolbar") {
            row(class = "prof-brand") {
                box(class = "prof-brand__icon") { Lucide(icon = lucide::ACTIVITY) }
                column(class = "prof-brand__text") {
                    text(class = "prof-brand__name") {{APP}}
                    text(class = "prof-brand__file") {{FILE}}
                }
            }
            Separator(orientation = SeparatorOrientation::Vertical, class = "prof-toolbar__rule")
            ButtonGroup(class = "prof-zoom") {
                ToolButton(tip = "Zoom out", keys = "S", class = "prof-zoom__out", disabled = widest, on_press = UnsyncCallback::new(move |()| session.zoom(2.0))) {
                    Lucide(icon = lucide::ZOOM_OUT)
                }
                ToolButton(tip = "Zoom in", keys = "W", class = "prof-zoom__in", disabled = narrowest, on_press = UnsyncCallback::new(move |()| session.zoom(0.5))) {
                    Lucide(icon = lucide::ZOOM_IN)
                }
                ToolButton(tip = "Zoom to fit", keys = "Home", class = "prof-zoom__fit", disabled = widest, on_press = UnsyncCallback::new(move |()| session.fit())) {
                    Lucide(icon = lucide::SCAN)
                }
            }
            ButtonGroup(class = "prof-slow") {
                ToolButton(tip = "Previous slow frame", keys = "[", class = "prof-slow__prev", disabled = first_slow, on_press = UnsyncCallback::new(move |()| session.step_slow(false))) {
                    Lucide(icon = lucide::SKIP_BACK)
                }
                ToolButton(tip = "Next slow frame", keys = "]", class = "prof-slow__next", disabled = last_slow, on_press = UnsyncCallback::new(move |()| session.step_slow(true))) {
                    Lucide(icon = lucide::SKIP_FORWARD)
                }
            }
            FindField(session = session)
            spacer()
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "prof-clear",
                disabled = nothing_picked,
                on:click = move |_| {
                    session.clear_pick();
                    session.select(None);
                }
            ) {
                Lucide(icon = lucide::X)
                "Clear selection"
            }
        }
    }
}
