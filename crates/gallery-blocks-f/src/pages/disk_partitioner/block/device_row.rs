use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui_primitives::use_roving_item;

use super::data::DEVICES;
use super::format;
use super::mini_bar::MiniBarProps;
use super::model::Bus;
use super::partitioner::Partitioner;

/// One disk in the sidebar: its model, path and size, a health dot, how many operations are
/// queued against it, and a strip of its partitions. The count's badge keeps its place while
/// hidden, so the row never changes shape.
#[component]
pub fn DeviceRow(parts: Partitioner, index: usize) -> impl IntoView {
    let device = &DEVICES[index];
    let icon = match device.bus {
        Bus::Nvme => lucide::CPU,
        Bus::Sata => lucide::HARD_DRIVE,
        Bus::Usb => lucide::USB,
    };
    let current = move || parts.device.get() == index;
    let pending = move || parts.pending_on(index);
    let flag = |on: bool| on.then(|| "true".to_owned());
    let label = format!("{}, {}", device.model, device.path());
    let node = NodeRef::new();
    let item = use_roving_item(node);
    // The shown disk is the list's tab stop, however it came to be shown.
    let follow = RenderEffect::new(move |_| {
        if let Some(item) = item
            && current()
        {
            item.activate();
        }
    });
    on_cleanup_local(move || drop(follow));

    view! {
        control(
            node_ref = node,
            class = "dpart-device",
            tabindex = move || item.map_or(Focus::Sequential, |item| item.tabindex().get()),
            a11y:role = {Role::Tab},
            a11y:label = label,
            a11y:description = {format!("Serial {}, {}", device.serial, device.smart_note)},
            a11y:selected = current,
            attr:data-current = move || flag(current()),
            on:focus_in = move |_| parts.show_device(index),
            on:click = move |_| parts.show_device(index)
        ) {
            row(class = "dpart-device__top") {
                box(class = "dpart-device__icon") { Lucide(icon = icon, size = IconSize::Md) }
                column(class = "dpart-device__titles") {
                    text(class = "dpart-device__model") {{device.model}}
                    text(class = "dpart-device__path") {
                        {format!("{} · {}", device.path(), format::sold(device.bytes))}
                    }
                }
                column(class = "dpart-device__marks") {
                    box(
                        class = "dpart-dot",
                        attr:data-smart = {Some(device.smart.slug().to_owned())}
                    )
                    box(class = "dpart-device__pending", attr:data-shown = move || flag(pending() > 0)) {
                        {move || pending().to_string()}
                    }
                }
            }
            MiniBar(parts = parts, device = index)
        }
    }
}
