use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::partitioner::Partitioner;

/// Asks before Apply, which is the one step that changes the disks.
#[component]
pub fn ConfirmDialog(parts: Partitioner) -> impl IntoView {
    let title = move || match parts.ops.with(Vec::len) {
        1 => "Apply 1 pending operation?".to_owned(),
        n => format!("Apply {n} pending operations?"),
    };
    let disks = move || {
        let mut devices = parts
            .ops
            .with(|ops| ops.iter().map(|o| o.device).collect::<Vec<_>>());
        devices.sort_unstable();
        devices.dedup();
        match devices.len() {
            1 => "one disk".to_owned(),
            n => format!("{n} disks"),
        }
    };
    let description = move || {
        format!(
            "This changes {}. Editing partitions can lose data if something goes wrong, so back up \
             anything you cannot replace before you go on.",
            disks()
        )
    };

    view! {
        AlertDialog(open = parts.drafts.confirm_open) {
            AlertDialogContent(class = "dpart-confirm") {
                AlertDialogHeader {
                    AlertDialogMedia(class = "dpart-confirm__media") { Lucide(icon = lucide::TRIANGLE_ALERT) }
                    AlertDialogTitle {{title}}
                    AlertDialogDescription {{description}}
                }
                AlertDialogFooter {
                    AlertDialogCancel {"Cancel"}
                    AlertDialogAction(
                        variant = ButtonVariant::Destructive,
                        class = "dpart-confirm__apply",
                        on:click = move |_| parts.start_apply()
                    ) {"Apply"}
                }
            }
        }
    }
}
