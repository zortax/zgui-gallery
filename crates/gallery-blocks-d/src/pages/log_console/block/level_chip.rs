use zgui::prelude::*;
use zgui::{component, view};

use super::line::Level;

/// A line's level as a small coloured chip. Every chip is as wide as the widest label, so the
/// source column starts at the same place on every row.
#[component]
pub fn LevelChip(level: Level) -> impl IntoView {
    view! {
        text(class = "logcon-chip", attr:data-level = level.key(), a11y:label = level.label()) {{level.chip()}}
    }
}
