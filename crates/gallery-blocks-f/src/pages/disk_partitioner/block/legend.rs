use zgui::prelude::*;
use zgui::{component, view};

use super::model::Fs;

/// What the bar's colours and patterns mean. It lists every file system, not only those on the
/// shown disk, so switching disks or making a partition never reflows it.
#[component]
pub fn Legend() -> impl IntoView {
    let systems = [
        Fs::Ext4,
        Fs::Btrfs,
        Fs::Xfs,
        Fs::Fat32,
        Fs::Ntfs,
        Fs::Swap,
        Fs::Iso9660,
    ];
    let items = systems
        .into_iter()
        .map(|fs| {
            view! {
                row(class = "dpart-legend__item") {
                    box(class = "dpart-swatch", attr:data-fs = {Some(fs.slug().to_owned())})
                    text {{fs.name()}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        row(class = "dpart-legend", a11y:hidden = true) {
            {items}
            spacer()
            row(class = "dpart-legend__item") {
                box(class = "dpart-swatch dpart-swatch--used")
                text {"used"}
            }
            row(class = "dpart-legend__item") {
                box(class = "dpart-swatch", attr:data-fs = {Some("free".to_owned())})
                text {"unallocated"}
            }
            row(class = "dpart-legend__item") {
                box(class = "dpart-swatch dpart-swatch--pending")
                text {"pending"}
            }
        }
    }
}
