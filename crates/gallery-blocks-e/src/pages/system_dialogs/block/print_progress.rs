use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{CURRENT, DOCUMENTS};
use super::dialogs::Dialogs;
use super::kind::Kind;

/// The job going out, in the dialog's own space: what is printing, the page being sent, and
/// a bar. It shares a cell with the settings and fades in over them.
#[component]
pub fn PrintProgress(dialogs: Dialogs, shown: Signal<bool, LocalStorage>) -> impl IntoView {
    let progress = move || dialogs.print_progress();
    let value = Signal::derive_local(move || Some(progress().1));

    view! {
        column(
            class = "sd-print__progress",
            attr:data-shown = move || Some(shown.get().to_string()),
            a11y:role = {Role::Status}
        ) {
            box(class = "sd-print__badge") { Lucide(icon = lucide::PRINTER) }
            text(class = "sd-print__job") {{format!("Printing “{}”", DOCUMENTS[CURRENT].name)}}
            text(class = "sd-print__sending") {{move || progress().0}}
            Progress(value = value, label = "Pages sent", class = "sd-print__bar")
            Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm, class = "sd-print__stop", on:click = move |_| dialogs.cancel(Kind::Print)) {
                "Cancel Printing"
            }
        }
    }
}
