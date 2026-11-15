use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::active_item::ActiveItem;
use super::kb::{Kb, Place};

/// One note's tab. The close button is always laid out and only shows on hover and on the
/// active tab, so the title never shifts to make room for it.
#[component]
pub fn NoteTab(kb: Kb, id: u32, item: ActiveItem) -> impl IntoView {
    let active = move || kb.place.get() == Place::Note(id);
    let title = move || kb.title(id);
    let node = NodeRef::new();
    item.track(node, active);

    view! {
        row(
            node_ref = node,
            class = "kb-tab",
            attr:data-active = move || active().then(|| "true".to_owned()),
            a11y:role = {Role::Tab},
            a11y:label = title,
            a11y:selected = active,
            on:click = move |ev| {
                if ev.button != Some(PointerButton::Secondary) {
                    kb.switch_tab(id);
                }
            }
        ) {
            text(class = "kb-tab__title") {{title}}
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "kb-tab__close",
                a11y:label = move || format!("Close {}", title()),
                on:click = move |ev: &mut EventCx<'_, events::Click>| {
                    ev.stop_propagation();
                    kb.close_tab(id);
                }
            ) {
                Lucide(icon = lucide::X, size = IconSize::Sm)
            }
        }
    }
}
