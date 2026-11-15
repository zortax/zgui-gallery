use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::model::Fs;
use super::partitioner::Partitioner;

/// The file systems Format as offers, each with its colour. Choosing one queues the format;
/// the one the partition already has is marked.
#[component]
pub fn FsItems(parts: Partitioner) -> impl IntoView {
    let current = move || parts.selected_part().map(|p| p.fs);
    Fs::CHOICES
        .into_iter()
        .map(|fs| {
            let choose = UnsyncCallback::new(move |()| parts.queue_format(fs));
            let flag = move || (current() == Some(fs)).then(|| "true".to_owned());
            view! {
                MenuItem(on_select = choose, class = "dpart-fs-item") {
                    box(class = "dpart-swatch", attr:data-fs = {Some(fs.slug().to_owned())})
                    text {{fs.name()}}
                    text(class = "dpart-fs-item__now", attr:data-shown = flag) {"current"}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>()
}
