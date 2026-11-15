use std::rc::Rc;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::dialogs::Dialogs;
use super::kind::{Kind, Place};

/// Where a dialog can be dragged from. In the page it is only a box; in a dialog's own
/// window, which has no title bar from the desktop, a press on it lets the desktop move the
/// window, and a double press is the desktop's to answer. Buttons sit outside it, so their
/// presses stay theirs.
#[component]
pub fn DragRegion(place: Place, class: &'static str, children: Children) -> impl IntoView {
    let drag = (place == Place::Window).then(|| Rc::new(use_window().move_drag_handler()));
    let on_press = move |ev: &mut EventCx<'_, events::PointerDown>| {
        if let Some(drag) = &drag {
            drag(ev);
        }
    };

    view! {
        column(class = class, on:pointer_down = on_press) {
            {children.into_view_once()}
        }
    }
}

/// The title in a dialog's header bar, the `sd-head` grid that keeps it centred whatever the
/// sides hold. In a dialog's own window it is the window's title bar.
#[component]
pub fn WindowTitle(place: Place, title: &'static str) -> impl IntoView {
    view! {
        DragRegion(place = place, class = "sd-head__title") {
            text(class = "sd-head__name", a11y:role = {Role::Heading}) {{title}}
        }
    }
}

/// The round close button at the end of a header bar: Cancel, by another name.
#[component]
pub fn CloseButton(dialogs: Dialogs, kind: Kind) -> impl IntoView {
    view! {
        Button(
            variant = ButtonVariant::Ghost,
            size = ButtonSize::IconSm,
            class = "sd-head__close",
            a11y:label = "Close",
            on:click = move |_| dialogs.cancel(kind)
        ) {
            Lucide(icon = lucide::X)
        }
    }
}
