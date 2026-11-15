use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::prelude::FocusScopeProps;

use super::data::{INITIALS, LONG_DAY, USER};
use super::format::time_of_day;
use super::shell::Shell;

/// The lock screen, over the whole desktop: the time, the day, who is signed in, and Unlock.
///
/// It is always mounted and only fades. While it is up, Tab stays inside it.
#[component]
pub fn LockScreen(shell: Shell) -> impl IntoView {
    let locked = Signal::derive_local(move || shell.locked.get());

    view! {
        box(class = "qs-lock", attr:data-locked = move || Some(locked.get().to_string())) {
            FocusScope(trapped = locked, options = FocusTrapOptions::MODAL, class = "qs-lock__scope") {
                column(class = "qs-lock__clock") {
                    text(class = "qs-lock__time") {{move || time_of_day(shell.now.get())}}
                    text(class = "qs-lock__day") {{LONG_DAY}}
                }
                column(class = "qs-lock__user", a11y:role = {Role::Dialog}, a11y:label = "Screen locked") {
                    Avatar(label = USER, class = "qs-lock__avatar") {{INITIALS}}
                    text(class = "qs-lock__name") {{USER}}
                    Button(class = "qs-lock__unlock", on:click = move |_| shell.unlock()) {
                        Lucide(icon = lucide::LOCK_OPEN)
                        "Unlock"
                    }
                }
            }
        }
    }
}
