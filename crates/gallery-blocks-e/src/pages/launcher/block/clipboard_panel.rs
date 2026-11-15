use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::clip_list::ClipListProps;
use super::clips::ClipFilter;
use super::state::Runner;

/// The clipboard history: what kinds to show, above the entries grouped by when they were
/// copied.
#[component]
pub fn ClipboardPanel(runner: Runner) -> impl IntoView {
    let filter = Binding::controlled(
        Signal::derive_local(move || vec![runner.clip_filter.get().key().to_owned()]),
        move |keys: Vec<String>| {
            // A single-choice group can be emptied by pressing its item again; All stands in.
            let key = keys.first().map_or("all", String::as_str);
            runner.clip_filter.set(ClipFilter::from_key(key));
            runner.select_first();
        },
    );
    view! {
        column(class = "launcher-clips") {
            row(class = "launcher-strip") {
                ToggleGroup(
                    value = filter,
                    size = ToggleSize::Sm,
                    label = "Show",
                    class = "launcher-filter"
                ) {
                    for kind in move || ClipFilter::ALL.to_vec(), key = |f: &ClipFilter| f.key() {
                        ToggleGroupItem(
                            value = kind.key(),
                            class = "launcher-filter__item",
                            on:pointer_down = |ev| ev.prevent_default()
                        ) {
                            {kind.label()}
                        }
                    }
                }
            }
            ClipList(runner = runner)
        }
    }
}
