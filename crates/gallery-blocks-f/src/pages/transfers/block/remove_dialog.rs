use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::client::Client;
use super::format;

/// Asks before removing a transfer, and whether its files go too. The button's two labels
/// share one slot, so ticking the box changes what it says and not its size.
#[component]
pub fn RemoveDialog(client: Client) -> impl IntoView {
    let toasts = StoredValue::new_local(use_toaster());
    // The dialog reads `removing`, which stays set after it closes, so its text holds while
    // it fades out.
    let subject = move || {
        let id = client.removing.get()?;
        client.with(id, |t| {
            (
                t.spec.name.clone(),
                t.done_bytes(),
                t.spec.save_path.clone(),
            )
        })
    };
    let title =
        move || subject().map_or_else(String::new, |(name, _, _)| format!("Remove “{name}”?"));
    let description = move || {
        subject().map_or_else(String::new, |(_, _, path)| {
            format!(
                "It leaves the list and stops transferring. Unless you delete them, its files stay in {path}."
            )
        })
    };
    let files = move || {
        subject().map_or_else(String::new, |(_, bytes, _)| {
            format!(
                "Also delete its files ({}) from the disk",
                format::size_text(bytes)
            )
        })
    };
    let deleting = move || client.delete_files.get() == Checked::Yes;
    let flag = |on: bool| on.then(|| "true".to_owned());
    let confirm = move |_: &mut EventCx<'_, events::Click>| {
        let Some((name, deleted)) = client.remove() else {
            return;
        };
        let detail = match deleted {
            Some(bytes) => format!(
                "Its files were deleted, freeing {}.",
                format::size_text(bytes)
            ),
            None => "Its files are still on the disk.".to_owned(),
        };
        toasts.with_value(|t| {
            if let Some(t) = t {
                t.push(Toast::new(format!("Removed “{name}”")).description(detail));
            }
        });
    };
    let check = NodeRef::new();

    view! {
        AlertDialog(open = client.remove_open) {
            AlertDialogContent(class = "xfer-remove") {
                AlertDialogHeader {
                    AlertDialogMedia(class = "xfer-remove__media") { Lucide(icon = lucide::TRASH_2) }
                    AlertDialogTitle(class = "xfer-remove__title") {{title}}
                    AlertDialogDescription {{description}}
                }
                row(class = "xfer-remove__option") {
                    Checkbox(node_ref = check, checked = client.delete_files, class = "xfer-remove__check")
                    Label(control = check, class = "xfer-remove__label") {{files}}
                }
                AlertDialogFooter {
                    AlertDialogCancel {"Cancel"}
                    AlertDialogAction(
                        variant = ButtonVariant::Destructive,
                        class = "xfer-remove__confirm",
                        on:click = confirm
                    ) {
                        stack(class = "xfer-swap") {
                            box(class = "xfer-swap__item", attr:data-shown = move || flag(!deleting())) {"Remove"}
                            box(class = "xfer-swap__item", attr:data-shown = move || flag(deleting())) {"Remove and delete files"}
                        }
                    }
                }
            }
        }
    }
}
