use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::chooser::Mode;
use super::chooser_footer::ChooserFooterProps;
use super::chooser_toolbar::ChooserToolbarProps;
use super::dialogs::Dialogs;
use super::file_list::FileListProps;
use super::files::Place as Location;
use super::fs::parent_of;
use super::header_bar::WindowTitleProps;
use super::kind::{Kind, Place};
use super::overwrite_alert::OverwriteAlertProps;
use super::places::PlacesProps;
use super::preview_pane::PreviewPaneProps;

/// The file chooser, as GTK lays it out: Cancel, the title and the answer in the header bar;
/// a path bar; the places, the list and a preview of the selection; and a footer with the
/// name to save under and the file type filter.
///
/// It has one size whatever folder it shows. Ctrl+L swaps the path bar for a location field
/// in the same slot, Alt+Up goes to the folder above, and Escape cancels.
#[component]
pub fn FileChooser(dialogs: Dialogs, kind: Kind, place: Place) -> impl IntoView {
    let chooser = dialogs.chooser;
    let mode = if kind == Kind::Save {
        Mode::Save
    } else {
        Mode::Open
    };
    let can_accept = Signal::derive_local(move || match mode {
        Mode::Open => chooser.selected.get().is_some(),
        Mode::Save => {
            matches!(chooser.place.get(), Location::Folder(_))
                && !chooser.name.with(|name| name.trim().is_empty())
        }
    });
    // The keyboard starts where the work is: in the list to open a file, in the name to save
    // one. The dialog's focus trap leaves a focus that is already inside it where it is.
    let start = if mode == Mode::Open {
        chooser.list
    } else {
        chooser.name_field
    };
    let focus_in = RenderEffect::new(move |done: Option<bool>| {
        if done == Some(true) {
            return true;
        }
        let bound = start.get().is_some();
        if bound {
            start.focus();
        }
        bound
    });
    on_cleanup_local(move || drop(focus_in));
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        let letter = |l: &str| ev.key.as_str().is_some_and(|k| k.eq_ignore_ascii_case(l));
        if ev.modifiers.control() && letter("l") {
            chooser.toggle_location();
        } else if ev.modifiers.alt() && matches!(ev.key, Key::Named(NamedKey::ArrowUp)) {
            if let Some(parent) = parent_of(chooser.place.get_untracked()) {
                chooser.go(parent);
            }
        } else {
            return;
        }
        ev.prevent_default();
        ev.stop_propagation();
    };

    view! {
        column(class = "sd-chooser", on:key_down = on_key) {
            box(class = "sd-head") {
                row(class = "sd-head__start") {
                    Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm, class = "sd-chooser__cancel", on:click = move |_| dialogs.cancel(kind)) {
                        "Cancel"
                    }
                }
                WindowTitle(place = place, title = kind.title())
                row(class = "sd-head__end") {
                    Button(
                        size = ButtonSize::Sm,
                        class = "sd-chooser__accept",
                        disabled = Signal::derive_local(move || !can_accept.get()),
                        on:click = move |_| dialogs.accept()
                    ) {
                        {if mode == Mode::Open { "Open" } else { "Save" }}
                    }
                }
            }
            ChooserToolbar(dialogs = dialogs)
            row(class = "sd-chooser__body") {
                Places(dialogs = dialogs)
                FileList(dialogs = dialogs)
                PreviewPane(dialogs = dialogs)
            }
            ChooserFooter(dialogs = dialogs, mode = mode)
            OverwriteAlert(dialogs = dialogs)
        }
    }
}
