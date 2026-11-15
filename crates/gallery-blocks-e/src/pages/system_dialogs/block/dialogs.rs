use gallery_kit::theme::ThemeState; // gallery:hide
use zgui::prelude::*;
use zgui::view::time::Timers;

use super::backup::Backup;
use super::chooser::{Chooser, Mode};
use super::data::DOCUMENTS;
use super::files::{Place as Location, REPORTS};
use super::kind::Kind;
use super::print::PrintJob;
use super::unsaved::Unsaved;

/// The block's state: which dialog is up and where, and each dialog's own part. Every field is
/// a signal handle or a stored value, so `Dialogs` is `Copy`, and its methods are the only code
/// that changes it.
///
/// One signal, `open`, says which dialog is up. The in-page layers and the dialog's own window
/// read the same signals, which belong to the application rather than to a window, so a dialog
/// shown in a window works on the same state as one shown in the page.
#[derive(Copy, Clone)]
pub struct Dialogs {
    pub open: RwSignal<Option<Kind>, LocalStorage>,
    /// The launcher's "Open as window" switch.
    pub as_window: RwSignal<bool, LocalStorage>,
    /// Whether the dialog that is up was opened in a window of its own.
    pub windowed: RwSignal<bool, LocalStorage>,
    /// What the editor's status bar last reported.
    pub status: RwSignal<String, LocalStorage>,
    /// Which of the editor's documents have unsaved changes.
    pub dirty: RwSignal<Vec<bool>, LocalStorage>,
    pub chooser: Chooser,
    pub print: PrintJob,
    pub backup: Backup,
    pub unsaved: Unsaved,
    pub about_tab: RwSignal<String, LocalStorage>,
    /// The window's timers, taken while the block was built, so a timer started from a dialog
    /// in another window, or from a popup, belongs to the block rather than to that surface.
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
    pub(super) windows: StoredValue<Option<Windows>, LocalStorage>,
    pub(super) window: StoredValue<Option<WindowHandle>, LocalStorage>,
    pub(super) theme: Option<ThemeState>, // gallery:hide
}

impl Dialogs {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new_local(None),
            as_window: RwSignal::new_local(false),
            windowed: RwSignal::new_local(false),
            status: RwSignal::new_local("Opened from ~/Documents/Reports".to_owned()),
            dirty: RwSignal::new_local(DOCUMENTS.iter().map(|d| d.unsaved_for.is_some()).collect()),
            chooser: Chooser::new(),
            print: PrintJob::new(),
            backup: Backup::new(),
            unsaved: Unsaved::new(),
            about_tab: RwSignal::new_local("about".to_owned()),
            timers: StoredValue::new_local(Timers::current()),
            windows: StoredValue::new_local(try_use_windows()),
            window: StoredValue::new_local(None),
            theme: use_local_context::<ThemeState>(), // gallery:hide
        }
    }

    /// Whether `kind` is up in the page, over the dimmed editor.
    pub fn in_page(self, kind: Kind) -> bool {
        self.open.get() == Some(kind) && !self.windowed.get()
    }

    /// Opens a dialog, in the page or, with the switch on, in a window of its own. Whatever
    /// was up first goes away.
    pub fn show(self, kind: Kind) {
        if self.open.get_untracked().is_some() {
            self.close();
        }
        self.prepare(kind);
        let windowed = self.as_window.get_untracked() && self.windows.with_value(Option::is_some);
        self.windowed.set(windowed);
        self.open.set(Some(kind));
        if windowed {
            self.open_window(kind);
        }
    }

    /// Each dialog opens as it would the first time: the chooser in Reports, the print
    /// dialog on the first sheet, the backup where it had got to.
    fn prepare(self, kind: Kind) {
        match kind {
            Kind::Open => self.chooser.reset(Mode::Open, Location::Folder(REPORTS)),
            Kind::Save => self.chooser.reset(Mode::Save, Location::Folder(REPORTS)),
            Kind::Print => self.print.reset(),
            Kind::Copy => self.backup.start(self),
            Kind::Close | Kind::Quit => {
                self.dirty
                    .set(DOCUMENTS.iter().map(|d| d.unsaved_for.is_some()).collect());
                self.unsaved.reset();
            }
            Kind::About => self.about_tab.set("about".to_owned()),
        }
    }

    /// Takes the dialog away, wherever it is. Focus goes back to the launcher button that
    /// opened it: in the page the dialog's focus trap restores it as it is released.
    pub fn close(self) {
        self.print.stop();
        self.backup.stop();
        self.chooser.confirm.set(false);
        self.open.set(None);
        self.close_window();
    }

    /// Closes with a result the editor reports in its status bar.
    pub fn finish(self, message: String) {
        self.status.set(message);
        self.close();
    }

    /// Cancel, the close button or Escape.
    pub fn cancel(self, kind: Kind) {
        match kind {
            Kind::Print if self.print.sent.get_untracked().is_some() => {
                self.print.stop();
                self.status.set("Printing cancelled".to_owned());
            }
            Kind::Copy => self.status.set(self.backup.cancelled_message()),
            _ => {}
        }
        self.close();
    }

    /// Escape steps out of the innermost thing first: the location field, then the dialog.
    pub fn escape(self, kind: Kind) {
        if matches!(kind, Kind::Open | Kind::Save) && self.chooser.editing.get_untracked() {
            self.chooser.close_location();
        } else {
            self.cancel(kind);
        }
    }
}
