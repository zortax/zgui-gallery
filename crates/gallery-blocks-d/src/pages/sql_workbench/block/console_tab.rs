use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::queries::QueryTab;
use super::workbench::Workbench;

/// One console's tab. Its end is one stacked cell: a dot while the console has unsaved
/// changes, the close button under the pointer or on the active tab. The last console cannot
/// be closed, so its button is disabled rather than gone.
#[component]
pub fn ConsoleTab(bench: Workbench, tab: QueryTab) -> impl IntoView {
    let queries = bench.queries;
    let id = tab.id;
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let active = move || queries.active.get() == id;
    let running = move || {
        bench
            .runner
            .running
            .with(|r| r.is_some_and(|r| r.tab == id))
    };
    let last = Signal::derive_local(move || queries.tabs.with(Vec::len) < 2);
    let title = tab.title.clone();

    view! {
        row(
            class = "sqlw-tab",
            attr:data-active = move || on(active()),
            attr:data-dirty = move || on(queries.is_dirty(id)),
            attr:data-running = move || on(running()),
            a11y:role = {Role::Tab},
            a11y:label = title.clone(),
            a11y:selected = move || active(),
            on:click = move |_| queries.active.set(id)
        ) {
            box(class = "sqlw-tab__icon") { Lucide(icon = lucide::FILE_CODE, size = IconSize::Sm) }
            text(class = "sqlw-tab__title") {{tab.title.clone()}}
            box(class = "sqlw-tab__end") {
                box(class = "sqlw-tab__dot")
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "sqlw-tab__close",
                    disabled = last,
                    a11y:label = format!("Close {title}"),
                    on:click = move |ev: &mut EventCx<'_, events::Click>| {
                        ev.stop_propagation();
                        queries.close(id);
                    }
                ) {
                    Lucide(icon = lucide::X, size = IconSize::Sm)
                }
            }
        }
    }
}
