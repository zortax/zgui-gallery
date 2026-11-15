use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::PROCESSES;
use super::lifecycle::descendants;
use super::monitor::Monitor;
use super::readings::index_of;

/// Asks before ending a process, naming what else ends with it.
#[component]
pub fn EndProcessDialog(monitor: Monitor) -> impl IntoView {
    let toasts = use_toaster();
    let open = Binding::controlled(
        Signal::derive_local(move || monitor.confirming.get()),
        move |open: bool| monitor.confirming.set(open),
    );
    // The dialog reads `ending`, which stays set after it closes, so its text holds while
    // it fades out.
    let subject = move || monitor.ending.get().and_then(index_of);
    let title =
        move || subject().map_or_else(String::new, |i| format!("End “{}”?", PROCESSES[i].name));
    let description = move || {
        let Some(i) = subject() else {
            return String::new();
        };
        let process = PROCESSES[i];
        // Untracked: once the process ends, the count must not change under the closing dialog.
        let children = monitor.ended.with_untracked(|ended| descendants(i, ended));
        let also = match children {
            0 => String::new(),
            1 => " and the 1 process it started".to_owned(),
            n => format!(" and the {n} processes it started"),
        };
        format!(
            "Process {} ({}){also} will be asked to quit. Anything unsaved in it may be lost.",
            process.pid, process.name
        )
    };
    let confirm = move |_: &mut EventCx<'_, events::Click>| {
        if let (Some((name, others)), Some(toasts)) = (monitor.end(), toasts) {
            let detail = match others {
                0 => "It has quit.".to_owned(),
                n => format!("It has quit, with {n} child processes."),
            };
            toasts.push(Toast::new(format!("Ended “{name}”")).description(detail));
        }
    };

    view! {
        AlertDialog(open = open) {
            AlertDialogContent(class = "sysmon-end") {
                AlertDialogHeader {
                    AlertDialogMedia(class = "sysmon-end__media") { Lucide(icon = lucide::OCTAGON_X) }
                    AlertDialogTitle {{move || title()}}
                    AlertDialogDescription {{move || description()}}
                }
                AlertDialogFooter {
                    AlertDialogCancel {"Cancel"}
                    AlertDialogAction(
                        variant = ButtonVariant::Destructive,
                        class = "sysmon-end__confirm",
                        on:click = confirm
                    ) {
                        "End process"
                    }
                }
            }
        }
    }
}
