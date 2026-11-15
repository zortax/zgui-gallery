use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::dialogs::Dialogs;
use super::header_bar::WindowTitleProps;
use super::kind::{Kind, Place};
use super::layout_settings::LayoutSettingsProps;
use super::print_preview::PrintPreviewProps;
use super::print_progress::PrintProgressProps;
use super::print_settings::PrintSettingsProps;

/// The print dialog: the settings beside a preview of the sheet they make, and, once Print is
/// pressed, the job's progress in their place.
///
/// The settings and the progress share one cell of the dialog's fixed size and cross-fade, so
/// printing never resizes the dialog. Print stays where it is, disabled while the printer is
/// offline, the range makes no sense, or a job is going out.
#[component]
pub fn PrintDialog(dialogs: Dialogs, place: Place) -> impl IntoView {
    let print = dialogs.print;
    let printing = move || print.sent.get().is_some();
    let shown = move |progress: bool| move || Some((printing() == progress).to_string());

    view! {
        column(class = "sd-print") {
            box(class = "sd-head") {
                row(class = "sd-head__start") {
                    Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm, class = "sd-print__cancel", on:click = move |_| dialogs.cancel(Kind::Print)) {
                        "Cancel"
                    }
                }
                WindowTitle(place = place, title = "Print")
                row(class = "sd-head__end") {
                    Button(
                        size = ButtonSize::Sm,
                        class = "sd-print__go",
                        disabled = Signal::derive_local(move || !dialogs.can_print()),
                        on:click = move |_| dialogs.start_print()
                    ) {
                        "Print"
                    }
                }
            }
            box(class = "sd-print__stack sd-stack") {
                row(class = "sd-print__panel", attr:data-shown = shown(false)) {
                    column(class = "sd-print__settings") {
                        PrintSettings(dialogs = dialogs)
                        LayoutSettings(dialogs = dialogs)
                    }
                    PrintPreview(dialogs = dialogs)
                }
                PrintProgress(dialogs = dialogs, shown = Signal::derive_local(printing))
            }
        }
    }
}
