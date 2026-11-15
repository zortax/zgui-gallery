use gallery_kit::icons::LucideProps;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::prelude::FocusScopeProps;

use super::session::Ending;
use super::shell::Shell;

/// The shell's own end-session dialog, over the dimmed desktop: what is about to happen, a
/// countdown, Cancel and the action. Escape cancels.
///
/// It is always mounted and only fades. The title and the action's icon keep the last ending
/// while it fades out, and the countdown is two digits in tabular figures, so nothing in the
/// dialog moves as it counts.
#[component]
pub fn EndSessionDialog(shell: Shell) -> impl IntoView {
    let open = Signal::derive_local(move || shell.asking_to_end().is_some());
    let last = StoredValue::new(Ending::PowerOff);
    let ending = move || {
        if let Some(ending) = shell.asking_to_end() {
            last.set_value(ending);
        }
        last.get_value()
    };
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if matches!(ev.key, Key::Named(NamedKey::Escape)) {
            shell.cancel_end();
            ev.prevent_default();
            ev.stop_propagation();
        }
    };

    view! {
        box(class = "qs-end", attr:data-open = move || Some(open.get().to_string())) {
            FocusScope(trapped = open, options = FocusTrapOptions::MODAL) {
                column(
                    class = "qs-end__card",
                    a11y:role = {Role::AlertDialog},
                    a11y:label = move || ending().title().to_owned(),
                    on:key_down = on_key
                ) {
                    box(class = "qs-end__badge") { Lucide(icon = Signal::derive_local(move || ending().icon())) }
                    text(class = "qs-end__title") {{move || ending().title()}}
                    text(class = "qs-end__message") {{move || ending().message(shell.grace.get())}}
                    row(class = "qs-end__actions") {
                        Button(variant = ButtonVariant::Outline, class = "qs-end__cancel", on:click = move |_| shell.cancel_end()) {
                            "Cancel"
                        }
                        Button(variant = ButtonVariant::Destructive, class = "qs-end__confirm", on:click = move |_| shell.end_session()) {
                            Lucide(icon = Signal::derive_local(move || ending().icon()))
                            text {{move || ending().title()}}
                        }
                    }
                }
            }
        }
    }
}
