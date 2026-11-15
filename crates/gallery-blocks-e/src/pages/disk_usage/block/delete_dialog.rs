use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::VOLUMES;
use super::format;
use super::usage::Usage;

/// Asks before deleting what is in the collector, and reports what was freed in a toast.
#[component]
pub fn DeleteDialog(usage: Usage) -> impl IntoView {
    let toasts = use_toaster();
    let open = Binding::controlled(
        Signal::derive_local(move || usage.confirming.get()),
        move |open: bool| usage.confirming.set(open),
    );
    let title = move || match usage.asked.get().0 {
        1 => "Delete 1 item?".to_owned(),
        n => format!("Delete {n} items?"),
    };
    let description = move || {
        let (_, bytes) = usage.asked.get();
        let volume = VOLUMES[usage.volume.get()].name;
        format!(
            "{} will be freed on {volume}. The items are removed for good and cannot be \
             restored from the trash.",
            format::bytes(bytes)
        )
    };
    let confirm = move |_: &mut EventCx<'_, events::Click>| {
        let (count, bytes) = usage.delete();
        if let Some(toasts) = toasts {
            let what = match count {
                1 => "Deleted 1 item".to_owned(),
                n => format!("Deleted {n} items"),
            };
            let volume = VOLUMES[usage.volume.get_untracked()].name;
            toasts.push(
                Toast::new(what)
                    .description(format!("{} freed on {volume}.", format::bytes(bytes))),
            );
        }
    };

    view! {
        AlertDialog(open = open) {
            AlertDialogContent(class = "dusage-confirm") {
                AlertDialogHeader {
                    AlertDialogMedia(class = "dusage-confirm__media") { Lucide(icon = lucide::TRASH_2) }
                    AlertDialogTitle {{move || title()}}
                    AlertDialogDescription {{move || description()}}
                }
                AlertDialogFooter {
                    AlertDialogCancel {"Cancel"}
                    AlertDialogAction(
                        variant = ButtonVariant::Destructive,
                        class = "dusage-confirm__delete",
                        on:click = confirm
                    ) {
                        "Delete"
                    }
                }
            }
        }
    }
}
