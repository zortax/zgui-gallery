use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::method_chip::MethodChipProps;
use super::workspace::Workspace;

/// One open request. Its end is the close button, which shows a dot instead of its × while the
/// request has unsaved changes or is on its way, and the × under the pointer or on a clean
/// active tab. The last tab cannot be closed, so its button is disabled rather than gone.
#[component]
pub fn RequestTab(ws: Workspace, id: u32) -> impl IntoView {
    let request = ws.request(id);
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let active = move || ws.active.get() == id;
    let last = Signal::derive_local(move || ws.open.with(Vec::len) < 2);
    let name = request.name();
    let tab = NodeRef::new();
    // Also once the tab exists: a tab opened active is built before its element is.
    let reveal = RenderEffect::new(move |_| {
        if active() && tab.get().is_some() {
            tab.scroll_to(ScrollTarget::IntoView, ScrollBehavior::Smooth);
        }
    });
    on_cleanup_local(move || drop(reveal));

    view! {
        row(
            node_ref = tab,
            class = "apic-tab",
            attr:data-active = move || on(active()),
            attr:data-dirty = move || on(request.is_dirty()),
            attr:data-sending = move || on(ws.sender.is_sending(id)),
            a11y:role = {Role::Tab},
            a11y:label = name,
            a11y:selected = move || active(),
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    ws.open_tab(id);
                }
            }
        ) {
            MethodChip(method = request.method)
            text(class = "apic-tab__title") {{name}}
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "apic-tab__close",
                disabled = last,
                a11y:label = format!("Close {name}"),
                on:pointer_down = move |ev: &mut EventCx<'_, events::PointerDown>| ev.stop_propagation(),
                on:click = move |_| ws.close_tab(id)
            ) {
                box(class = "apic-tab__dot")
                box(class = "apic-tab__x") { Lucide(icon = lucide::X, size = IconSize::Sm) }
            }
        }
    }
}
