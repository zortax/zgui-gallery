use zgui::prelude::*;
use zgui_ui::prelude::Binding;

use super::data::{Step, is_email};

/// One person to invite: their address and role, each a signal of its own so a row edits
/// itself without touching the list.
#[derive(Copy, Clone)]
pub struct Invite {
    pub id: u32,
    pub email: RwSignal<String, LocalStorage>,
    pub role: RwSignal<String, LocalStorage>,
}

/// Every answer of the wizard and where in it we are. All fields are signal handles, so the
/// struct is `Copy` and each step reads and writes the same state.
#[derive(Copy, Clone)]
pub struct Wizard {
    pub step: RwSignal<Step, LocalStorage>,
    pub done: RwSignal<bool, LocalStorage>,
    /// Steps whose Continue has been pressed, so their errors show.
    pub tried: RwSignal<Vec<Step>, LocalStorage>,
    pub name: RwSignal<String, LocalStorage>,
    pub email: RwSignal<String, LocalStorage>,
    pub password: RwSignal<String, LocalStorage>,
    pub workspace: RwSignal<String, LocalStorage>,
    pub team_size: RwSignal<String, LocalStorage>,
    pub invites: RwSignal<Vec<Invite>, LocalStorage>,
    pub theme: RwSignal<String, LocalStorage>,
    pub zone: RwSignal<String, LocalStorage>,
    pub digest: RwSignal<bool, LocalStorage>,
    pub mentions: RwSignal<bool, LocalStorage>,
    pub tips: RwSignal<bool, LocalStorage>,
}

impl Wizard {
    pub fn new() -> Self {
        let wizard = Self {
            step: RwSignal::new_local(Step::Account),
            done: RwSignal::new_local(false),
            tried: RwSignal::new_local(Vec::new()),
            name: RwSignal::new_local("Maya Patel".to_owned()),
            email: RwSignal::new_local("maya@".to_owned()),
            password: RwSignal::new_local(String::new()),
            workspace: RwSignal::new_local(String::new()),
            team_size: RwSignal::new_local("small".to_owned()),
            invites: RwSignal::new_local(Vec::new()),
            theme: RwSignal::new_local("system".to_owned()),
            zone: RwSignal::new_local("lisbon".to_owned()),
            digest: RwSignal::new_local(true),
            mentions: RwSignal::new_local(true),
            tips: RwSignal::new_local(false),
        };
        wizard.add_invite("jonas@acme.studio");
        wizard.add_invite("");
        wizard
    }

    pub fn add_invite(self, email: &str) {
        let id = self
            .invites
            .with_untracked(|all| all.iter().map(|i| i.id).max().unwrap_or(0) + 1);
        let invite = Invite {
            id,
            email: RwSignal::new_local(email.to_owned()),
            role: RwSignal::new_local("member".to_owned()),
        };
        self.invites.update(|all| all.push(invite));
    }

    pub fn remove_invite(self, id: u32) {
        self.invites.update(|all| all.retain(|i| i.id != id));
    }

    /// Whether the errors of `step` are on show.
    pub fn showing(self, step: Step) -> bool {
        self.tried.with(|tried| tried.contains(&step))
    }

    // What is wrong with each answer, if anything.

    pub fn name_error(self) -> Option<&'static str> {
        self.name
            .with(|n| n.trim().is_empty())
            .then_some("Tell us what to call you.")
    }

    pub fn email_error(self) -> Option<&'static str> {
        (!self.email.with(|e| is_email(e))).then_some("That doesn't look like an email address.")
    }

    pub fn password_error(self) -> Option<&'static str> {
        let password = self.password.get();
        if password.chars().count() < 8 {
            Some("Use at least 8 characters.")
        } else if !password.chars().any(|c| c.is_ascii_digit()) {
            Some("Add at least one number.")
        } else {
            None
        }
    }

    pub fn workspace_error(self) -> Option<&'static str> {
        let name = self.workspace.get();
        if name.trim().chars().count() < 3 {
            Some("Workspace names need at least 3 characters.")
        } else {
            None
        }
    }

    pub fn invite_error(email: &str) -> Option<&'static str> {
        (!email.trim().is_empty() && !is_email(email)).then_some("Check this address.")
    }

    /// Whether every answer of `step` is acceptable.
    pub fn valid(self, step: Step) -> bool {
        match step {
            Step::Account => {
                self.name_error().is_none()
                    && self.email_error().is_none()
                    && self.password_error().is_none()
            }
            Step::Workspace => self.workspace_error().is_none(),
            Step::Invite => self.invites.with(|all| {
                all.iter()
                    .all(|i| i.email.with(|e| Self::invite_error(e).is_none()))
            }),
            Step::Preferences => true,
        }
    }

    /// Continues when the step is valid, and shows its errors either way.
    pub fn next(self) {
        let step = self.step.get_untracked();
        self.tried.update(|tried| {
            if !tried.contains(&step) {
                tried.push(step);
            }
        });
        if !self.valid(step) {
            return;
        }
        match Step::ALL.get(step.index() + 1) {
            Some(next) => self.step.set(*next),
            None => self.done.set(true),
        }
    }

    pub fn back(self) {
        let step = self.step.get_untracked();
        if let Some(previous) = step.index().checked_sub(1).and_then(|i| Step::ALL.get(i)) {
            self.step.set(*previous);
        }
    }

    /// Goes back to a step already passed, from the stepper.
    pub fn go_to(self, step: Step) {
        if step.index() < self.step.get_untracked().index() {
            self.step.set(step);
        }
    }

    pub fn restart(self) {
        self.done.set(false);
        self.step.set(Step::Account);
    }

    pub fn invites_to_send(self) -> usize {
        self.invites.with(|all| {
            all.iter()
                .filter(|i| i.email.with(|e| !e.trim().is_empty()))
                .count()
        })
    }
}

/// A single-choice toggle group bound to one string that always has a value: the group
/// shows it, and pressing the chosen item again changes nothing.
pub fn one_of(value: RwSignal<String, LocalStorage>) -> Binding<Vec<String>> {
    Binding::controlled(
        Signal::derive_local(move || vec![value.get()]),
        move |next: Vec<String>| {
            if let Some(choice) = next.into_iter().next() {
                value.set(choice);
            }
        },
    )
}
