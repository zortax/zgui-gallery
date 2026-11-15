use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::format;
use super::hint_line::HintLineProps;
use super::model::Fs;
use super::partitioner::Partitioner;
use super::size_field::SizeFieldProps;
use super::strip::{StripProps, pieces};

/// New: a partition at the start of the selected free space, with its size (a slider and a
/// field), file system and label. A preview strip shows how much of the free space it takes,
/// and the message line under the fields is always there.
#[component]
pub fn NewDialog(parts: Partitioner) -> impl IntoView {
    let d = parts.drafts;
    let problem = Signal::derive_local(move || parts.new_problem());
    let hint = Signal::derive_local(move || parts.new_hint());
    let bad_size = Signal::derive_local(move || parts.new_size().is_err());
    let blocked = Signal::derive_local(move || problem.with(Option::is_some));
    let bad_label = Signal::derive_local(move || !bad_size.get() && problem.with(Option::is_some));
    let preview = Signal::derive_local(move || {
        let size = parts.new_size().unwrap_or(d.size.get() as u64);
        let free = d.free.get();
        let fs = d.fs();
        pieces(&[
            (
                size.min(free),
                fs.slug(),
                Some(fs.overhead(size) as f64 / size.max(1) as f64),
            ),
            (free.saturating_sub(size), "free", None),
        ])
    });
    let place = move || {
        let device = parts.dev();
        format!(
            "In {} of unallocated space on {}. It starts at the beginning of the space, aligned to 1 MiB.",
            format::size(d.free.get()),
            device.path()
        )
    };
    let label_field = NodeRef::new();
    let fs_items = || {
        Fs::CHOICES
            .into_iter()
            .map(|fs| view! { SelectItem(value = fs.name()) {{fs.name()}} }.into_view())
            .collect::<Vec<_>>()
    };

    view! {
        Dialog(open = d.new_open) {
            DialogContent(class = "dpart-dialog dpart-new") {
                DialogHeader {
                    DialogTitle {"Create new partition"}
                    DialogDescription {{place}}
                }
                Strip(pieces = preview, class = "dpart-new__strip")
                column(class = "dpart-form") {
                    SizeField(
                        label = "New size",
                        value = d.size,
                        text = d.size_text,
                        min = 1.0,
                        max = d.free.get_untracked() as f64,
                        invalid = bad_size
                    )
                    row(class = "dpart-form__pair") {
                        column(class = "dpart-field") {
                            Label(class = "dpart-field__label") {"File system"}
                            Select(value = d.fs) {
                                SelectTrigger(class = "dpart-new__fs", label = "File system") { SelectValue() }
                                SelectContent {{fs_items()}}
                            }
                        }
                        column(class = "dpart-field") {
                            Label(control = label_field, class = "dpart-field__label") {"Label"}
                            Input(
                                node_ref = label_field,
                                value = d.label,
                                placeholder = "none",
                                invalid = bad_label,
                                class = "dpart-new__label"
                            )
                        }
                    }
                    HintLine(hint = hint, problem = problem)
                }
                DialogFooter {
                    DialogClose(variant = ButtonVariant::Outline) {"Cancel"}
                    Button(
                        class = "dpart-new__add",
                        disabled = blocked,
                        on:click = move |_| parts.confirm_new()
                    ) {"Add"}
                }
            }
        }
    }
}
