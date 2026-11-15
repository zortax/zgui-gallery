use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::format;
use super::log_view::LogViewProps;
use super::partitioner::Partitioner;

/// Apply's progress. Every part has a fixed size: the current operation and its step are one
/// ellipsized line each in fixed slots, the two bars and the clock never change shape, and the
/// details log scrolls inside a box of fixed height, so the dialog does not move while it works.
/// It cannot be dismissed until the work is done.
#[component]
pub fn ProgressDialog(parts: Partitioner) -> impl IntoView {
    let run = parts.run;
    let done = Signal::derive_local(move || run.done.get());
    let busy = Signal::derive_local(move || !run.done.get());
    let shown = move |on: bool| on.then(|| "true".to_owned());
    let op_value = Signal::derive_local(move || Some(run.op_progress.get()));
    let all_value = Signal::derive_local(move || Some(run.overall.get()));
    let op_percent = move || format!("{:>3.0}%", run.op_progress.get());
    let counted = move || {
        let total = run.total.get();
        let finished = if run.done.get() {
            total
        } else {
            run.index.get()
        };
        format!("{finished} of {total}")
    };
    let step = move || match run.step.get() {
        s if s.is_empty() && run.done.get() => "Nothing left to do.".to_owned(),
        s => s,
    };

    view! {
        Dialog(open = run.open) {
            DialogContent(
                class = "dpart-dialog dpart-progress",
                dismiss_on_outside_press = false,
                dismiss_on_escape = done,
                dismiss_control = false
            ) {
                DialogHeader {
                    DialogTitle {"Applying pending operations"}
                    DialogDescription {
                        "This can take a while, depending on how much data has to move. Keep the disks connected."
                    }
                }
                row(class = "dpart-progress__now") {
                    stack(class = "dpart-progress__state") {
                        box(class = "dpart-progress__state-item", attr:data-shown = move || shown(busy.get())) {
                            Spinner(label = "Working")
                        }
                        box(class = "dpart-progress__state-item dpart-progress__state-item--done", attr:data-shown = move || shown(done.get())) {
                            Lucide(icon = lucide::CIRCLE_CHECK, size = IconSize::Md)
                        }
                    }
                    column(class = "dpart-progress__titles") {
                        box(class = "dpart-progress__current") {{move || run.current.get()}}
                        box(class = "dpart-progress__step") {{step}}
                    }
                }
                column(class = "dpart-progress__bars") {
                    row(class = "dpart-progress__caption") {
                        text {"Current operation"}
                        text(class = "dpart-progress__num") {{op_percent}}
                    }
                    Progress(value = op_value, label = "Current operation", class = "dpart-progress__bar")
                    row(class = "dpart-progress__caption") {
                        text {"Completed operations"}
                        text(class = "dpart-progress__num") {{counted}}
                    }
                    Progress(value = all_value, label = "All operations", class = "dpart-progress__bar")
                }
                row(class = "dpart-progress__caption dpart-progress__clock") {
                    text {"Elapsed"}
                    text(class = "dpart-progress__num") {{move || format::clock(run.elapsed.get())}}
                }
                LogView(parts = parts)
                DialogFooter {
                    Button(
                        class = "dpart-progress__close",
                        disabled = busy,
                        on:click = move |_| parts.close_progress()
                    ) {"Close"}
                }
            }
        }
    }
}
