use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::diff::Status;
use super::repo::{Entry, Repo};
use super::staging::{Slot, SlotKind};
use super::status_letter::StatusLetterProps;

/// One changed file in a staging list: its status, its name and folder, and the button that
/// moves it to the other list. A double-click moves it too.
///
/// The row is keyed by its file and outlives a move between the lists, so which list it is in
/// is read from its slot. The button's two faces share one stacked cell.
#[component]
pub fn StagingEntry(repo: Repo, place: Memo<Option<Slot>>) -> impl IntoView {
    let entry = Memo::new(move |_| {
        place.with(|s| match s.as_ref().map(|s| &s.kind) {
            Some(SlotKind::File(entry)) => Some(entry.clone()),
            _ => None,
        })
    });
    let current = move || {
        entry.get().unwrap_or(Entry {
            path: String::new(),
            staged: false,
        })
    };
    let path = current().path;
    let staged = move || entry.with(|e| e.as_ref().is_some_and(|e| e.staged));
    let picked = move || repo.picked.with(|p| p.is_some() && *p == entry.get());
    let file = repo.change(&path).map(|c| c.file);
    let status = file.as_ref().map_or(Status::Modified, |f| f.status);
    let name = file.as_ref().map_or(String::new(), |f| f.name().to_owned());
    let dir = file.as_ref().map_or(String::new(), |f| match &f.from {
        Some(from) => format!("from {from}"),
        None => f.dir().to_owned(),
    });
    let node = NodeRef::new();
    let named = RenderEffect::new(move |_| repo.mark_pick(node, picked()));
    on_cleanup_local(move || {
        drop(named);
        repo.mark_pick(node, false);
    });
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let label = {
        let path = path.clone();
        move || format!("{} {path}", if staged() { "Unstage" } else { "Stage" })
    };

    view! {
        row(
            node_ref = node,
            class = "gitc-entry",
            attr:data-picked = move || on(picked()),
            attr:data-staged = move || on(staged()),
            a11y:role = {Role::ListBoxOption},
            a11y:label = {let p = path.clone(); move || format!("{p}, {}", if staged() { "staged" } else { "not staged" })},
            a11y:selected = picked,
            on:pointer_down = move |ev| {
                if ev.primary {
                    repo.picked.set(Some(current()));
                    repo.files.focus();
                }
            },
            on:double_click = move |_| repo.toggle(&current())
        ) {
            StatusLetter(status = status)
            text(class = "gitc-entry__name") {{name}}
            text(class = "gitc-entry__dir") {{dir}}
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "gitc-entry__toggle",
                a11y:label = label,
                on:click = move |ev: &mut EventCx<'_, events::Click>| {
                    ev.stop_propagation();
                    repo.toggle(&current());
                }
            ) {
                stack(class = "gitc-swap") {
                    box(class = "gitc-swap__face", attr:data-on = move || on(!staged())) {
                        Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                    }
                    box(class = "gitc-swap__face", attr:data-on = move || on(staged())) {
                        Lucide(icon = lucide::MINUS, size = IconSize::Sm)
                    }
                }
            }
        }
    }
}
