use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::fs_items::FsItemsProps;
use super::model::Fs;
use super::partitioner::Partitioner;
use super::reasons::Action;

/// The context menu of the selected piece. Items that do not apply are disabled rather than
/// left out, so the menu has the same shape for every piece. Mounting happens at once; the
/// rest are queued.
#[component]
pub fn PartMenu(parts: Partitioner) -> impl IntoView {
    let off = move |action: Action| Signal::derive_local(move || parts.why_not(action).is_some());
    let act = move |run: fn(Partitioner)| UnsyncCallback::new(move |()| run(parts));
    let mounted = move || parts.selected_part().is_some_and(|p| p.mounted);
    let swap = move || parts.selected_part().is_some_and(|p| p.fs == Fs::Swap);
    let mount_text = move || match (swap(), mounted()) {
        (true, true) => "Swapoff",
        (true, false) => "Swapon",
        (false, true) => "Unmount",
        (false, false) => "Mount",
    };

    view! {
        MenuItem(on_select = act(Partitioner::toggle_mount), disabled = off(Action::Mount)) {
            if move || mounted() {
                Lucide(icon = lucide::UNPLUG)
            } else {
                Lucide(icon = lucide::PLUG)
            }
            text {{mount_text}}
        }
        MenuSeparator()
        MenuItem(on_select = act(Partitioner::open_new), disabled = off(Action::New), shortcut = "Enter") {
            Lucide(icon = lucide::SQUARE_PLUS)
            "New…"
        }
        MenuItem(
            destructive = true,
            on_select = act(Partitioner::queue_delete),
            disabled = off(Action::Delete),
            shortcut = "Del"
        ) {
            Lucide(icon = lucide::TRASH_2)
            "Delete"
        }
        MenuItem(on_select = act(Partitioner::open_resize), disabled = off(Action::Resize), shortcut = "Enter") {
            Lucide(icon = lucide::MOVE_HORIZONTAL)
            "Resize/Move…"
        }
        MenuSub {
            MenuSubTrigger(disabled = off(Action::Format)) {
                Lucide(icon = lucide::BRUSH_CLEANING)
                "Format as"
            }
            MenuSubContent(class = "dpart-menu") { FsItems(parts = parts) }
        }
        MenuItem(on_select = act(Partitioner::open_label), disabled = off(Action::Label)) {
            Lucide(icon = lucide::TAG)
            "Label…"
        }
        MenuItem(on_select = act(Partitioner::queue_check), disabled = off(Action::Check)) {
            Lucide(icon = lucide::SHIELD_CHECK)
            "Check"
        }
    }
}
