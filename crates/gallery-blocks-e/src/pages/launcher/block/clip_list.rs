use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::clip_row::ClipRowProps;
use super::clips::{Clip, ClipGroup};
use super::heading::HeadingProps;
use super::state::Runner;

/// The clipboard entries under Pinned, Today and Earlier.
///
/// Rows are keyed by the clip's id and placed with `translateY`: pinning one slides it up into
/// Pinned, deleting one fades it while the rest close the gap, and something copied from the
/// launcher appears at the top as the others slide down.
#[component]
pub fn ClipList(runner: Runner) -> impl IntoView {
    let height = move || Some(format!("{}px", runner.clip_layout.with(|l| l.height)));
    let empty = move || runner.clip_layout.with(|l| l.order.is_empty());

    view! {
        box(class = "launcher-list") {
            box(
                class = "launcher-list__scroll",
                node_ref = runner.clip_scroll,
                a11y:role = {Role::ListBox},
                a11y:label = "Clipboard history"
            ) {
                box(class = "launcher-list__rows", style:height = height) {
                    for at in move || (0..ClipGroup::ALL.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                        Heading(
                            title = ClipGroup::ALL[at].title(),
                            place = Signal::derive_local(move || runner.clip_layout.with(|l| l.heads[at]))
                        )
                    }
                    for clip in move || runner.clips.get(), key = |c: &Clip| c.id {
                        ClipRow(runner = runner, clip = clip)
                    }
                }
            }
            column(class = "launcher-empty", attr:data-shown = move || Some(empty().to_string())) {
                Lucide(icon = lucide::CLIPBOARD_X)
                text(class = "launcher-empty__title") {"Nothing copied matches"}
                text(class = "launcher-empty__hint") {"Copy something, or show every kind."}
            }
        }
    }
}
