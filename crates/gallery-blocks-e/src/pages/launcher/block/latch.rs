use zgui::prelude::*;

use super::data::ENTRIES;
use super::state::Current;

/// Follows what `pick` finds in the current item while it finds something, and keeps the last
/// thing it found otherwise, so a preview that is fading out still shows what it showed.
pub fn latch<T>(current: Memo<Current>, pick: fn(&Current) -> Option<T>) -> Memo<Option<T>>
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    Memo::new(move |prev: Option<&Option<T>>| {
        current.with(pick).or_else(|| prev.cloned().flatten())
    })
}

/// The entry `pick` finds in the current item, latched the same way. Before it has found
/// any, the first entry it would find.
pub fn latch_entry(
    current: Memo<Current>,
    pick: fn(&Current) -> Option<usize>,
) -> Signal<usize, LocalStorage> {
    let first = (0..ENTRIES.len())
        .find(|i| pick(&Current::Entry(*i)).is_some())
        .unwrap_or(0);
    let latched = latch(current, pick);
    Signal::derive_local(move || latched.get().unwrap_or(first))
}

/// Follows `place` while it gives one and keeps the last otherwise, so a row or a cell that
/// the layout hides fades where it was.
pub fn hold<T: Copy + 'static>(place: impl Fn() -> Option<T>, start: T) -> impl Fn() -> T {
    let last = StoredValue::new_local(start);
    move || {
        if let Some(at) = place() {
            last.set_value(at);
        }
        last.get_value()
    }
}
