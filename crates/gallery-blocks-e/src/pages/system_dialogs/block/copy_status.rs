use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{COPY_DEVICE, COPY_FROM, COPY_SOURCE, COPY_TO, COPY_TOTAL};
use super::dialogs::Dialogs;
use super::files::DEVICE_FREE;
use super::format::thousands;
use super::kind::Kind;

/// The copy under way. "1,204 of 3,000 files · 18.4 MB/s · About 2 minutes left" is
/// three slots of fixed width in tabular figures, so the count, the rate and the time change
/// in place. Pause and Resume are two labels in one slot.
#[component]
pub fn CopyStatus(dialogs: Dialogs, shown: Signal<bool, LocalStorage>) -> impl IntoView {
    let backup = dialogs.backup;
    let percent = Signal::derive_local(move || Some(backup.done.get() / COPY_TOTAL as f64 * 100.0));
    let rate = move || {
        if backup.paused.get() {
            "Paused".to_owned()
        } else {
            format!("{:.1} MB/s", backup.rate.get())
        }
    };
    let flag = |on: bool| Some(on.to_string());

    view! {
        column(
            class = "sd-copy__panel sd-copy__status",
            attr:data-shown = move || flag(shown.get()),
            attr:data-paused = move || flag(backup.paused.get())
        ) {
            row(class = "sd-copy__what") {
                box(class = "sd-copy__badge") { Lucide(icon = lucide::HARD_DRIVE_DOWNLOAD) }
                column(class = "sd-copy__titles") {
                    text(class = "sd-copy__title") {{format!("Copying “{COPY_FROM}” to “{COPY_TO}”")}}
                    row(class = "sd-copy__line", a11y:role = {Role::Status}) {
                        text(class = "sd-copy__count") {{move || thousands(backup.files_done())}}
                        text {{format!("of {} files", thousands(COPY_TOTAL))}}
                        text(class = "sd-copy__dot") {"·"}
                        text(class = "sd-copy__rate") {{rate}}
                        text(class = "sd-copy__dot") {"·"}
                        text(class = "sd-copy__left") {{move || backup.left()}}
                    }
                }
            }
            Progress(value = percent, label = "Files copied", class = "sd-copy__bar")
            box(class = "sd-copy__route") {
                text(class = "sd-copy__route-label") {"File"}
                text(class = "sd-copy__name") {{move || backup.current_name()}}
                text(class = "sd-copy__route-label") {"From"}
                text(class = "sd-copy__route-place") {{COPY_SOURCE}}
                text(class = "sd-copy__route-label") {"To"}
                text(class = "sd-copy__route-place") {{format!("{COPY_DEVICE} › {COPY_TO} · {DEVICE_FREE}")}}
            }
            row(class = "sd-copy__actions") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    class = "sd-copy__pause",
                    a11y:label = move || if backup.paused.get() { "Resume" } else { "Pause" },
                    on:click = move |_| backup.toggle_pause()
                ) {
                    stack(class = "sd-swap sd-stack") {
                        row(attr:data-shown = move || flag(!backup.paused.get())) {
                            Lucide(icon = lucide::PAUSE)
                            text {"Pause"}
                        }
                        row(attr:data-shown = move || flag(backup.paused.get())) {
                            Lucide(icon = lucide::PLAY)
                            text {"Resume"}
                        }
                    }
                }
                Button(variant = ButtonVariant::Destructive, size = ButtonSize::Sm, class = "sd-copy__cancel", on:click = move |_| dialogs.cancel(Kind::Copy)) {
                    "Cancel"
                }
            }
        }
    }
}
