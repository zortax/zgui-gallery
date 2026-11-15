use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::repo::Repo;
use super::staging::{Slot, SlotKind};
use super::staging_entry::StagingEntryProps;

/// One row of the staging column, placed at its slot's offset.
///
/// The offset is read through a memo of this row's own slot, so a change elsewhere in the lists
/// moves this row only when its place actually changes, and the transform's transition makes
/// the move a slide.
#[component]
pub fn StagingRow(repo: Repo, slots: Memo<Vec<Slot>>, key: String) -> impl IntoView {
    let slot = Memo::new(move |_| slots.with(|s| s.iter().find(|slot| slot.key == key).cloned()));
    let y = move || slot.with(|s| s.as_ref().map_or(0.0, |s| s.y));
    let kind = slot.with_untracked(|s| s.as_ref().map(|s| s.kind.clone()));
    let body = match kind {
        Some(SlotKind::Head(staged)) => {
            AnyView::new(view! { ListHead(repo = repo, staged = staged) })
        }
        Some(SlotKind::Empty(staged)) => AnyView::new(view! {
            text(class = "gitc-stage__none") {{if staged { "Nothing staged yet" } else { "No unstaged changes" }}}
        }),
        Some(SlotKind::File(_)) => AnyView::new(view! { StagingEntry(repo = repo, place = slot) }),
        None => AnyView::new(()),
    };

    view! {
        box(class = "gitc-stage__slot", style:transform = move || Some(format!("translateY({}px)", y()))) {
            {body}
        }
    }
}

/// A list's heading: its name, how many files it holds, and the button that moves them all.
#[component]
fn ListHead(repo: Repo, staged: bool) -> impl IntoView {
    let count = move || repo.count(staged);
    let (title, action, icon) = if staged {
        ("Staged", "Unstage all", lucide::LIST_MINUS)
    } else {
        ("Unstaged", "Stage all", lucide::LIST_PLUS)
    };
    let class = if staged {
        "gitc-stage__head gitc-stage__head--staged"
    } else {
        "gitc-stage__head gitc-stage__head--unstaged"
    };

    view! {
        row(class = class) {
            text(class = "gitc-pane-head__title") {{title}}
            text(class = "gitc-stage__count") {{move || count().to_string()}}
            spacer()
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconXs,
                        class = "gitc-stage__all",
                        disabled = Signal::derive_local(move || count() == 0),
                        a11y:label = action,
                        on:click = move |ev: &mut EventCx<'_, events::Click>| {
                            ev.stop_propagation();
                            if staged { repo.unstage_all() } else { repo.stage_all() }
                        }
                    ) {
                        Lucide(icon = icon, size = IconSize::Sm)
                    }
                }
                TooltipContent {{action}}
            }
        }
    }
}
