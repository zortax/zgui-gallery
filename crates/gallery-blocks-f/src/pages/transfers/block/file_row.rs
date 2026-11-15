use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::client::Client;
use super::file_tree::{Entry, file_icon};
use super::format;
use super::transfer::{FilePriority, Transfer};

/// Every file row's height, in CSS pixels, as `block.css` sets it.
pub const FILE_ROW_H: f32 = 34.0;

/// One file or folder of the Files tab, placed by `translateY` at its place among the rows
/// that show. A folder folds and unfolds what is in it; its priority sets all of it, and reads
/// "Mixed" when its files differ.
#[component]
pub fn FileRow(client: Client, entry: Entry, shown: Memo<Vec<String>>) -> impl IntoView {
    let id = entry.transfer;
    let folder = entry.file.is_none();
    let path = entry.path.clone();
    let name = entry.name().to_owned();
    let depth = entry.depth;
    // The files this row stands for: itself, or everything in the folder.
    let (files, bytes) = client
        .swarm
        .with_untracked(|s| {
            s.get(id).map(|t| {
                let files: Vec<usize> = (0..t.spec.files.len())
                    .filter(|&i| {
                        entry.file == Some(i) || (folder && entry.holds(&t.spec.files[i].path))
                    })
                    .collect();
                let bytes = files.iter().map(|&i| t.spec.files[i].bytes as f64).sum();
                (files, bytes)
            })
        })
        .unwrap_or_default();
    let files = StoredValue::new(files);
    let key = StoredValue::new(path);
    let last = StoredValue::new(0usize);
    let slot = move || shown.with(|s| key.with_value(|k| s.iter().position(|p| p == k)));
    let place = move || {
        if let Some(at) = slot() {
            last.set_value(at);
        }
        Some(format!(
            "translateY({}px)",
            last.get_value() as f32 * FILE_ROW_H
        ))
    };
    let hidden = move || slot().is_none();
    let now = Memo::new(move |_| {
        files.with_value(|files| {
            client
                .with(id, |t| FileNow::of(t, files))
                .unwrap_or_default()
        })
    });
    let done = move || now.with(|n| n.done);
    let priority = Binding::controlled(
        Signal::derive_local(move || now.with(|n| n.priority.clone())),
        move |key: String| {
            let priority = FilePriority::from_key(&key);
            for i in files.get_value() {
                client.set_file(id, i, priority);
            }
        },
    );
    let skipped = move || now.with(|n| n.priority == FilePriority::Skip.key());
    let folded = move || key.with_value(|k| client.folded.with(|f| f.contains(k)));
    let toggle = move |_: &mut EventCx<'_, events::Click>| {
        let path = key.get_value();
        client
            .folded
            .update(move |f| match f.iter().position(|p| *p == path) {
                Some(at) => {
                    f.remove(at);
                }
                None => f.push(path),
            });
    };
    let icon = if folder {
        lucide::FOLDER
    } else {
        file_icon(&name)
    };
    let flag = |on: bool| on.then(|| "true".to_owned());

    view! {
        row(
            class = "xfer-file",
            style:transform = place,
            attr:data-hidden = move || flag(hidden()),
            attr:data-skipped = move || flag(skipped()),
            a11y:role = {Role::TreeItem},
            a11y:label = name.clone(),
            a11y:hidden = hidden
        ) {
            row(class = "xfer-cell xfer-file__name", attr:data-column = "file", var:--depth = depth.to_string()) {
                control(
                    class = "xfer-file__twisty",
                    attr:data-folder = flag(folder),
                    attr:data-folded = move || flag(folded()),
                    tabindex = Focus::Programmatic,
                    a11y:label = "Fold or unfold the folder",
                    on:click = toggle
                ) {
                    Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm)
                }
                box(class = "xfer-file__icon", attr:data-folder = flag(folder)) { Lucide(icon = icon, size = IconSize::Sm) }
                text(class = "xfer-cell__text") {{name.clone()}}
            }
            text(class = "xfer-cell xfer-cell--end xfer-num", attr:data-column = "fsize") {{format::size_text(bytes)}}
            row(class = "xfer-cell", attr:data-column = "fdone") {
                box(class = "xfer-bar xfer-bar--file") {
                    box(class = "xfer-bar__fill", style:transform = move || Some(format!("scaleX({:.3})", done())))
                }
                text(class = "xfer-cell__percent") {{move || format::percent(done())}}
            }
            box(class = "xfer-cell", attr:data-column = "fprio") {
                Select(value = priority) {
                    SelectTrigger(size = SelectTriggerSize::Sm, label = format!("Priority of {name}"), class = "xfer-file__priority") {
                        SelectValue(placeholder = "Mixed")
                    }
                    SelectContent(class = "xfer-select") {
                        SelectItem(value = "high") {
                            Lucide(icon = lucide::CHEVRONS_UP, size = IconSize::Sm)
                            "High"
                        }
                        SelectItem(value = "normal") {
                            Lucide(icon = lucide::EQUAL, size = IconSize::Sm)
                            "Normal"
                        }
                        SelectItem(value = "skip") {
                            Lucide(icon = lucide::BAN, size = IconSize::Sm)
                            "Skip"
                        }
                    }
                }
            }
        }
    }
}

/// What a row shows that changes as the transfer goes on.
#[derive(Clone, PartialEq, Default)]
struct FileNow {
    /// How much of its files is there, from 0 to 1.
    done: f64,
    /// The priority all its files share, or none ("Mixed") when they differ.
    priority: String,
}

impl FileNow {
    fn of(t: &Transfer, files: &[usize]) -> Self {
        let (mut total, mut have) = (0.0, 0.0);
        for &i in files {
            let f = &t.spec.files[i];
            total += f.bytes as f64;
            have += t.pieces.span(f.first, f.last) * f.bytes as f64;
        }
        let first = files.first().map(|&i| t.files[i]);
        let agreed = files.iter().all(|&i| Some(t.files[i]) == first);
        Self {
            done: if total > 0.0 { have / total } else { 0.0 },
            priority: first
                .filter(|_| agreed)
                .map_or("", FilePriority::key)
                .to_owned(),
        }
    }
}
