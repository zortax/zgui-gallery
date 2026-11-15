use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Entry, format_size};
use super::file_icon::FileIconProps;
use super::files::Files;

/// The facts about one entry.
#[component]
pub fn EntryDetails(files: Files, entry: Entry) -> impl IntoView {
    let id = entry.id;
    let location = move || {
        let mut path = files.path(id);
        path.pop();
        path.iter()
            .map(|e| e.name.as_str())
            .collect::<Vec<_>>()
            .join(" / ")
    };
    let size = move || format_size(files.size_of(id));
    let count = move || files.children(id).len();
    let folder = entry.is_folder();

    view! {
        column(class = "explorer-details__body") {
            box(class = "explorer-details__preview", attr:data-kind = entry.kind.key()) {
                FileIcon(kind = entry.kind, size = IconSize::Lg, class = "explorer-details__icon")
            }
            column(class = "explorer-details__title") {
                text(class = "explorer-details__name") {{entry.name.clone()}}
                text(class = "explorer-details__kind") {
                    {move || if folder {
                        format!("Folder · {}", plural(count(), "item"))
                    } else {
                        format!("{} · {}", entry.kind.describe(), size())
                    }}
                }
            }
            Separator()
            column(class = "explorer-details__facts") {
                row(class = "explorer-fact") {
                    text(class = "explorer-fact__label") {"Size"}
                    text(class = "explorer-fact__value") {{move || size()}}
                }
                row(class = "explorer-fact") {
                    text(class = "explorer-fact__label") {"Modified"}
                    text(class = "explorer-fact__value") {{entry.modified}}
                }
                row(class = "explorer-fact") {
                    text(class = "explorer-fact__label") {"Where"}
                    text(class = "explorer-fact__value") {{move || location()}}
                }
                row(class = "explorer-fact") {
                    text(class = "explorer-fact__label") {"Shared"}
                    text(class = "explorer-fact__value") {"Only you"}
                }
            }
            row(class = "explorer-details__actions") {
                Button(size = ButtonSize::Sm, on:click = move |_| files.activate(id)) {
                    Lucide(icon = lucide::FOLDER_OPEN)
                    "Open"
                }
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                    Lucide(icon = lucide::SHARE_2)
                    "Share"
                }
            }
        }
    }
}

/// `3, "item"` becomes `3 items`.
fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}
