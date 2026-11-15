use zgui::prelude::*;
#[allow(unused_imports)]
use zgui::reactive::store::reactive_stores;
use zgui::reactive::{Patch, Store};
use zgui_ui::prelude::*;

/// Every preference on every page, in one store.
///
/// A store wakes only the readers of the field that changed, so typing a bio does not touch the
/// notification switches. The panes are rebuilt each time they are shown; keeping the values
/// here, above them, is what lets a page be left and come back unchanged.
#[derive(Clone, Debug, PartialEq, Store, Patch)]
pub struct Preferences {
    pub name: String,
    pub username: String,
    pub email: String,
    pub bio: String,
    pub language: String,
    pub timezone: String,
    pub two_factor: bool,
    pub product_updates: bool,
    pub security_alerts: bool,
    pub weekly_digest: bool,
    pub mentions: bool,
    pub direct_messages: bool,
    pub reminders: bool,
    pub notify: String,
    pub theme: String,
    pub font: String,
    pub reduce_motion: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            name: "Sofia Davis".to_owned(),
            username: "sofia".to_owned(),
            email: "sofia@acme.dev".to_owned(),
            bio: "Design lead at Acme. I care about calm interfaces and quick feedback loops."
                .to_owned(),
            language: "en".to_owned(),
            timezone: "europe-berlin".to_owned(),
            two_factor: true,
            product_updates: true,
            security_alerts: true,
            weekly_digest: false,
            mentions: true,
            direct_messages: true,
            reminders: false,
            notify: "mentions".to_owned(),
            theme: "system".to_owned(),
            font: "geist".to_owned(),
            reduce_motion: false,
        }
    }
}

/// A two-way binding onto one field of the store, for any control's `value` or `checked`.
pub fn bind<T, F>(field: F) -> Binding<T>
where
    T: Clone + PartialEq + 'static,
    F: Get<Value = T> + Set<Value = T> + Copy + 'static,
{
    Binding::controlled(Signal::derive_local(move || field.get()), move |next: T| {
        field.set(next);
    })
}

/// The store the settings block provides.
pub fn use_preferences() -> Store<Preferences> {
    use_local_context::<Store<Preferences>>().expect("the settings block provides Preferences")
}
