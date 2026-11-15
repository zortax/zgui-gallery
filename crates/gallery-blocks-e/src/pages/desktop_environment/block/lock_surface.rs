use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::prelude::*;

use super::data::{INITIALS, LONG_DAY, USER};
use super::desktop::Desktop;
use super::format::time_of_day;

/// The locked screen: the blurred desktop, the time, and the user with an Unlock button,
/// which takes the focus as the screen locks.
#[component]
pub fn LockSurface(desktop: Desktop, surface: NodeRef) -> impl IntoView {
    let presence = use_presence();
    let unlock = NodeRef::new();
    let focus = RenderEffect::new(move |_| {
        if unlock.get().is_some() {
            unlock.focus();
        }
    });
    on_cleanup_local(move || drop(focus));

    view! {
        column(
            node_ref = surface,
            class = "de-lock",
            attr:data-presence = move || presence.map(|p| p.state_name().to_owned()),
            a11y:role = {Role::Dialog},
            a11y:label = "Locked"
        ) {
            column(class = "de-lock__clock") {
                text(class = "de-lock__time") {{move || time_of_day(desktop.now.get())}}
                text(class = "de-lock__date") {{LONG_DAY}}
            }
            column(class = "de-lock__user") {
                Avatar(label = USER, size = AvatarSize::Lg, class = "de-lock__avatar") {{INITIALS}}
                text(class = "de-lock__name") {{USER}}
                Button(
                    node_ref = unlock,
                    class = "de-lock__unlock",
                    on:click = move |_| desktop.unlock()
                ) {
                    Lucide(icon = lucide::LOCK)
                    "Unlock"
                }
            }
        }
    }
}
