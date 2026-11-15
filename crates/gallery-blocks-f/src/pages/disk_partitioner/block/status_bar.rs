use zgui::prelude::*;
use zgui::{component, view};

use super::format;
use super::partitioner::Partitioner;
use super::plan::free_space;

/// The line along the bottom: what is selected, then the device, its partition table, how many
/// operations are pending and how much is unallocated, each in a slot of fixed width with
/// tabular figures. The selection takes the room left and ellipsizes.
#[component]
pub fn StatusBar(parts: Partitioner) -> impl IntoView {
    let selection = move || match parts.selected_seg() {
        Some(seg) => match seg.part {
            Some(p) => format!(
                "/dev/{} · {} · {}",
                Partitioner::name_of(&p),
                p.fs.name(),
                format::size(p.size)
            ),
            None => format!("Unallocated · {}", format::size(seg.size)),
        },
        None => "Nothing selected".to_owned(),
    };
    let pending = move || match parts.ops.with(Vec::len) {
        1 => "1 operation pending".to_owned(),
        n => format!("{n} operations pending"),
    };
    let free = move || {
        let device = parts.device.get();
        let mib = parts.live.with(|p| free_space(device, p));
        format!("{} unallocated", format::size(mib))
    };

    view! {
        row(class = "dpart-status", a11y:role = {Role::Status}) {
            text(class = "dpart-status__selection") {{selection}}
            text(class = "dpart-status__slot dpart-status__device") {{move || parts.dev().path()}}
            text(class = "dpart-status__slot dpart-status__table") {
                {move || parts.dev().table.name().to_uppercase().replace("MSDOS", "MBR")}
            }
            text(class = "dpart-status__slot dpart-status__pending") {{pending}}
            text(class = "dpart-status__slot dpart-status__free") {{free}}
        }
    }
}
