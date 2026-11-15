use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::{Orientation, RovingFocusProps};

use super::console::Console;
use super::data::{Kind, SOURCES};
use super::line::grouped;
use super::scope::Scope;
use super::source_item::SourceItemProps;

/// The sources the journal holds, with how many lines each wrote in the time range.
///
/// One tab stop for the whole list; the arrow keys move between sources. The list has a fixed
/// length, so it never grows a scrollbar while the counts change.
#[component]
pub fn Sources(console: Console) -> impl IntoView {
    let count_of = move |kind: Option<Kind>| {
        Signal::derive_local(move || {
            console.source_counts.with(|counts| {
                counts
                    .iter()
                    .zip(SOURCES)
                    .filter(|(_, source)| kind.is_none_or(|kind| source.kind == kind))
                    .map(|(n, _)| *n)
                    .sum::<usize>()
            })
        })
    };
    let item = move |index: usize| {
        let source = &SOURCES[index];
        let count = Signal::derive_local(move || console.source_counts.with(|c| c[index]));
        view! {
            SourceItem(
                console = console,
                scope = Scope::One(index as u8),
                icon = source.icon,
                label = source.name,
                count = count,
                nested = source.kind == Kind::App
            )
        }
        .into_view()
    };
    let system = (0..SOURCES.len())
        .filter(|i| SOURCES[*i].kind == Kind::System)
        .map(item)
        .collect::<Vec<_>>();
    let all_apps = view! {
        SourceItem(
            console = console,
            scope = Scope::Kind(Kind::App),
            icon = lucide::APP_WINDOW,
            label = "All applications",
            count = count_of(Some(Kind::App))
        )
    };
    let apps = std::iter::once(all_apps.into_view())
        .chain(
            (0..SOURCES.len())
                .filter(|i| SOURCES[*i].kind == Kind::App)
                .map(item),
        )
        .collect::<Vec<_>>();
    let total = count_of(None);

    view! {
        column(class = "logcon-sources") {
            row(class = "logcon-pane-head") {
                text(class = "logcon-pane-head__title") {"Sources"}
                text(class = "logcon-pane-head__meta") {{move || grouped(total.get())}}
            }
            RovingFocus(orientation = Orientation::Vertical, class = "logcon-sources__list", a11y:role = {Role::ListBox}, a11y:label = "Sources") {
                SourceItem(console = console, scope = Scope::All, icon = lucide::LAYERS, label = "All sources", count = total)
                text(class = "logcon-sources__heading") {"System"}
                {system}
                text(class = "logcon-sources__heading") {"Applications"}
                {apps}
            }
        }
    }
}
