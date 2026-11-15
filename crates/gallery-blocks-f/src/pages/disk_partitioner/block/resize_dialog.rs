use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::format;
use super::hint_line::HintLineProps;
use super::partitioner::Partitioner;
use super::size_field::SizeFieldProps;
use super::strip::{StripPiece, StripProps, pieces};

/// Resize/Move: the free space before the partition and its new size, typed or set with a
/// slider, with the stretch of disk it can use drawn twice, as it is and as it will be.
#[component]
pub fn ResizeDialog(parts: Partitioner) -> impl IntoView {
    let d = parts.drafts;
    let part = move || d.target.get().and_then(|id| parts.part(id));
    let problem = Signal::derive_local(move || parts.resize_to().err().filter(|e| !e.is_empty()));
    // Nothing to queue while the fields are wrong or still say where the partition is.
    let blocked = Signal::derive_local(move || {
        parts
            .resize_to()
            .map_or(true, |to| part().is_some_and(|p| (p.start, p.size) == to))
    });
    let bad_size = Signal::derive_local(move || {
        let size = format::parse_mib(&d.resize_text.get());
        let room = d.room.get();
        !matches!((size, room), (Some(n), Some(r)) if (r.min..=r.max).contains(&n))
    });
    let bad_before = Signal::derive_local(move || !bad_size.get() && parts.resize_to().is_err());
    let strip = move |start: u64, size: u64| -> Vec<StripPiece> {
        let (Some(p), Some(r)) = (part(), d.room.get()) else {
            return Vec::new();
        };
        let used =
            p.fs.holds_files()
                .then(|| p.used as f64 / size.max(1) as f64);
        pieces(&[
            (start - r.lo, "free", None),
            (size, p.fs.slug(), used),
            (r.hi - start - size, "free", None),
        ])
    };
    let before =
        Signal::derive_local(move || part().map_or(Vec::new(), |p| strip(p.start, p.size)));
    let after = Signal::derive_local(move || match (parts.resize_to(), part()) {
        (Ok((start, size)), _) => strip(start, size),
        (Err(_), Some(p)) => strip(p.start, p.size),
        _ => Vec::new(),
    });
    let title = move || {
        part().map_or(String::new(), |p| {
            format!("Resize/Move /dev/{}", Partitioner::name_of(&p))
        })
    };
    let about = move || {
        part().map_or(String::new(), |p| {
            format!(
                "{} holding {}. Free space before it moves its start; the size moves its end.",
                p.fs.name(),
                format::size(p.used)
            )
        })
    };
    let hint = Signal::derive_local(move || {
        d.room.get().map_or(String::new(), |r| {
            format!("Between {} and {}.", format::mib(r.min), format::mib(r.max))
        })
    });
    let following = move || match parts.resize_to() {
        Ok((start, size)) => d
            .room
            .get()
            .map_or(String::new(), |r| format::mib(r.hi - start - size)),
        Err(_) => "—".to_owned(),
    };
    let before_field = NodeRef::new();

    view! {
        Dialog(open = d.resize_open) {
            DialogContent(class = "dpart-dialog dpart-resize") {
                DialogHeader {
                    DialogTitle {{title}}
                    DialogDescription {{about}}
                }
                column(class = "dpart-compare") {
                    text(class = "dpart-compare__label") {"Before"}
                    Strip(pieces = before, class = "dpart-compare__strip")
                    text(class = "dpart-compare__label") {"After"}
                    Strip(pieces = after, class = "dpart-compare__strip")
                }
                column(class = "dpart-form") {
                    row(class = "dpart-form__pair") {
                        column(class = "dpart-field") {
                            Label(control = before_field, class = "dpart-field__label") {"Free space before"}
                            InputGroup(class = "dpart-resize__before", invalid = bad_before) {
                                InputGroupInput(
                                    node_ref = before_field,
                                    value = d.before_text,
                                    invalid = bad_before,
                                    class = "dpart-resize__before-input"
                                )
                                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                                    InputGroupText {"MiB"}
                                }
                            }
                        }
                        column(class = "dpart-field") {
                            Label(class = "dpart-field__label") {"Free space after"}
                            box(class = "dpart-resize__after") {{following}}
                        }
                    }
                    SizeField(
                        label = "New size",
                        value = d.resize,
                        text = d.resize_text,
                        min = d.room.get_untracked().map_or(1, |r| r.min) as f64,
                        max = d.room.get_untracked().map_or(1, |r| r.max) as f64,
                        invalid = bad_size
                    )
                    HintLine(hint = hint, problem = problem)
                }
                DialogFooter {
                    DialogClose(variant = ButtonVariant::Outline) {"Cancel"}
                    Button(
                        class = "dpart-resize__apply",
                        disabled = blocked,
                        on:click = move |_| parts.confirm_resize()
                    ) {"Resize/Move"}
                }
            }
        }
    }
}
