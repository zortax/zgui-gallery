//! The page's table of contents.

use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};

/// One heading of the page.
#[derive(Clone)]
pub struct TocEntry {
    /// The heading text.
    pub title: String,
    /// The heading element, to scroll to.
    pub target: NodeRef,
    /// Whether it is a sub-heading.
    pub nested: bool,
}

/// The headings a page registered, in document order.
#[derive(Copy, Clone)]
pub(crate) struct TocRegistry(pub(crate) RwSignal<Vec<TocEntry>, LocalStorage>);

/// Where the shell finds the current page's registry.
#[derive(Copy, Clone)]
pub(crate) struct TocSlot(pub(crate) RwSignal<Option<TocRegistry>, LocalStorage>);

impl TocRegistry {
    /// Provides a fresh registry for the page being built and publishes it to the shell.
    pub(crate) fn provide() {
        let registry = Self(RwSignal::new_local(Vec::new()));
        provide_local_context(registry);
        if let Some(slot) = use_local_context::<TocSlot>() {
            slot.0.set(Some(registry));
        }
    }

    /// Adds a heading.
    pub(crate) fn register(title: String, target: NodeRef, nested: bool) {
        if let Some(registry) = use_local_context::<Self>() {
            registry.0.update(|entries| {
                entries.push(TocEntry {
                    title,
                    target,
                    nested,
                })
            });
        }
    }
}

/// Provides the slot pages publish their headings to. The shell calls it above both the page
/// host and the rail.
pub fn provide_toc_slot() {
    provide_local_context(TocSlot(RwSignal::new_local(None)));
}

/// The headings of the page on screen, for the rail beside it. Empty before a page registers.
#[must_use]
pub fn use_toc() -> Signal<Vec<TocEntry>, LocalStorage> {
    let slot = use_local_context::<TocSlot>();
    Signal::derive_local(move || {
        slot.and_then(|slot| slot.0.get())
            .map(|registry| registry.0.get())
            .unwrap_or_default()
    })
}

/// The rail that lists the page's headings and scrolls to one when it is pressed.
#[component]
pub fn Toc() -> impl IntoView {
    let entries = use_toc();
    let shown = move || entries.get().into_iter().enumerate().collect::<Vec<_>>();

    view! {
        column(class = "doc-toc", a11y:label = "On this page") {
            if move || !entries.with(Vec::is_empty) {
                text(class = "doc-toc__title") {"On this page"}
            } else {}
            for pair in move || shown(), key = |(index, entry): &(usize, TocEntry)| (*index, entry.title.clone()) {
                control(
                    class = "doc-toc__item",
                    attr:data-nested = {let nested = pair.1.nested; move || nested.then(|| "true".to_owned())},
                    tabindex = Focus::Programmatic,
                    a11y:role = {Role::Link},
                    on:click = {
                        let target = pair.1.target;
                        move |_| target.scroll_to(ScrollTarget::IntoViewStart, ScrollBehavior::Smooth)
                    }
                ) {
                    text {{pair.1.title.clone()}}
                }
            }
        }
    }
}
