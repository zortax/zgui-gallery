use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::PROCESSES;
use super::monitor::Monitor;

/// The search over the processes, the tree switch and how many rows are shown.
#[component]
pub fn ProcessToolbar(monitor: Monitor) -> impl IntoView {
    // The field writes through `search`, which also reorders the rows straight away.
    let query = Binding::controlled(
        Signal::derive_local(move || monitor.query.get()),
        move |text: String| monitor.search(text),
    );
    let tree = Binding::controlled(
        Signal::derive_local(move || monitor.tree.get()),
        move |on: bool| monitor.set_tree(on),
    );
    let empty = Signal::derive_local(move || monitor.query.with(String::is_empty));
    let count = move || {
        let shown = monitor.rows.with(Vec::len);
        let alive = PROCESSES.len() - monitor.ended.with(Vec::len);
        format!("{shown} of {alive}")
    };

    view! {
        row(class = "sysmon-toolbar") {
            InputGroup(class = "sysmon-toolbar__search") {
                InputGroupAddon { Lucide(icon = lucide::SEARCH) }
                InputGroupInput(
                    value = query,
                    placeholder = "Filter by name, user, command or ID",
                    a11y:label = "Filter processes"
                )
                // The clear button is always there, so the field never changes width; it is
                // disabled and faded while there is nothing to clear.
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupButton(
                        size = InputGroupButtonSize::IconXs,
                        disabled = empty,
                        class = "sysmon-toolbar__clear",
                        a11y:label = "Clear filter",
                        on:click = move |_| monitor.search(String::new())
                    ) {
                        Lucide(icon = lucide::X)
                    }
                }
            }
            Toggle(
                pressed = tree,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                label = "Show processes under their parents"
            ) {
                Lucide(icon = lucide::LIST_TREE)
                "Tree"
            }
            spacer()
            row(class = "sysmon-toolbar__count") {
                text(class = "sysmon-toolbar__shown") {{move || count()}}
                text {"processes"}
            }
        }
    }
}
