use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::backup::Resolution;
use super::data::{CONFLICTS, COPY_TO};
use super::dialogs::Dialogs;
use super::format::size;

/// The question a copy stops for: the destination has a file by this name. The two files side
/// by side, then Skip, Keep Both and Replace, with Apply to All for the files after it.
///
/// It keeps the last file's name while it fades out, so its text does not change on the way.
#[component]
pub fn ConflictPanel(dialogs: Dialogs, shown: Signal<bool, LocalStorage>) -> impl IntoView {
    let backup = dialogs.backup;
    let last = StoredValue::new(0usize);
    let conflict = move || {
        if let Some(index) = backup.conflict.get() {
            last.set_value(index);
        }
        CONFLICTS[last.get_value()]
    };
    let apply = Binding::controlled(
        Signal::derive_local(move || {
            if backup.apply_all.get() {
                Checked::Yes
            } else {
                Checked::No
            }
        }),
        move |checked: Checked| backup.apply_all.set(checked == Checked::Yes),
    );
    let answer = move |resolution: Resolution| {
        move |_: &mut EventCx<'_, events::Click>| {
            backup.resolve(resolution);
        }
    };

    view! {
        column(
            class = "sd-copy__panel sd-conflict",
            attr:data-shown = move || Some(shown.get().to_string()),
            a11y:role = {Role::Group},
            a11y:label = "File conflict"
        ) {
            text(class = "sd-conflict__title") {
                {move || format!("A file named “{}” already exists in “{COPY_TO}”", conflict().1)}
            }
            text(class = "sd-conflict__body") {"Replacing it overwrites the file with the one being copied."}
            row(class = "sd-conflict__files") {
                column(class = "sd-conflict__file") {
                    text(class = "sd-conflict__which") {"Existing file"}
                    row(class = "sd-conflict__fact") { Lucide(icon = lucide::FILE) text {{move || size(conflict().2)}} }
                    text(class = "sd-conflict__when") {"Modified 30 Sep 2026"}
                }
                box(class = "sd-conflict__arrow") { Lucide(icon = lucide::ARROW_RIGHT) }
                column(class = "sd-conflict__file") {
                    text(class = "sd-conflict__which") {"Replace with"}
                    row(class = "sd-conflict__fact") { Lucide(icon = lucide::FILE) text {{move || size(conflict().3)}} }
                    text(class = "sd-conflict__when") {"Modified today, 08:10"}
                }
            }
            row(class = "sd-conflict__actions") {
                row(class = "sd-check") {
                    Checkbox(checked = apply, a11y:label = "Apply this action to all files")
                    text {"Apply to all"}
                }
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm, class = "sd-conflict__skip", on:click = answer(Resolution::Skip)) {"Skip"}
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm, class = "sd-conflict__both", on:click = answer(Resolution::KeepBoth)) {"Keep Both"}
                Button(size = ButtonSize::Sm, class = "sd-conflict__replace", on:click = answer(Resolution::Replace)) {"Replace"}
            }
        }
    }
}
