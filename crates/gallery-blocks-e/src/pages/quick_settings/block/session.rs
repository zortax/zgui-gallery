use core::time::Duration;

use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui_ui::prelude::Binding;

use super::shell::Shell;

/// How long the end-session dialog waits before acting by itself, in seconds.
pub const GRACE: u32 = 60;
/// How long the screen stays dark while the session ends.
const DARK: Duration = Duration::from_millis(2_800);

/// A way to end the session, from the power menu.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    LogOut,
    Restart,
    PowerOff,
}

impl Ending {
    pub fn title(self) -> &'static str {
        match self {
            Self::LogOut => "Log Out",
            Self::Restart => "Restart",
            Self::PowerOff => "Power Off",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::LogOut => lucide::LOG_OUT,
            Self::Restart => lucide::ROTATE_CW,
            Self::PowerOff => lucide::POWER,
        }
    }

    /// What the dialog says, with the seconds left.
    pub fn message(self, seconds: u32) -> String {
        let what = match self {
            Self::LogOut => "You will be logged out",
            Self::Restart => "The system will restart",
            Self::PowerOff => "The system will power off",
        };
        format!("{what} automatically in {seconds:02} seconds.")
    }

    /// What the dark screen says meanwhile.
    pub fn progress(self) -> &'static str {
        match self {
            Self::LogOut => "Logging out…",
            Self::Restart => "Restarting…",
            Self::PowerOff => "Powering off…",
        }
    }
}

/// The surfaces the desktop opens over itself. At most one is open, and the shell holds which,
/// so locking or ending the session closes whatever is up.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Surface {
    PowerMenu,
    EndSession(Ending),
}

/// Ending the session: the power menu, the dialog that counts down, and the dark screen.
impl Shell {
    /// Whether one surface is open, as the `open` binding of the component that shows it.
    pub fn surface_open(self, surface: Surface) -> Binding<bool> {
        Binding::controlled(
            Signal::derive_local(move || self.surface.get() == Some(surface)),
            move |open: bool| {
                if open {
                    self.surface.set(Some(surface));
                } else if self.surface.get_untracked() == Some(surface) {
                    self.surface.set(None);
                }
            },
        )
    }

    /// The ending the dialog is asking about, if it is open.
    pub fn asking_to_end(self) -> Option<Ending> {
        match self.surface.get() {
            Some(Surface::EndSession(ending)) => Some(ending),
            _ => None,
        }
    }

    /// Opens the end-session dialog, which counts down from [`GRACE`].
    pub fn ask_to_end(self, ending: Ending) {
        self.close();
        self.grace.set(GRACE);
        self.surface.set(Some(Surface::EndSession(ending)));
    }

    pub fn cancel_end(self) {
        self.surface.set(None);
    }

    /// Ends the session: the screen goes dark for a moment, then the lock screen comes up as
    /// if the machine had come back.
    pub fn end_session(self) {
        let Some(ending) = self.asking_to_end_untracked() else {
            return;
        };
        self.surface.set(None);
        self.ending.set(Some(ending));
        self.dark.set_value(Some(set_timeout(DARK, move || {
            self.ending.set(None);
            self.locked.set(true);
        })));
    }

    fn asking_to_end_untracked(self) -> Option<Ending> {
        match self.surface.get_untracked() {
            Some(Surface::EndSession(ending)) => Some(ending),
            _ => None,
        }
    }

    /// Suspending locks the screen, which is what a machine wakes up to.
    pub fn suspend(self) {
        self.surface.set(None);
        self.lock();
    }

    /// A second of the dialog's countdown; at zero it acts.
    pub(super) fn tick_grace(self) {
        if self.asking_to_end_untracked().is_none() {
            return;
        }
        let left = self.grace.get_untracked().saturating_sub(1);
        self.grace.set(left);
        if left == 0 {
            self.end_session();
        }
    }
}
