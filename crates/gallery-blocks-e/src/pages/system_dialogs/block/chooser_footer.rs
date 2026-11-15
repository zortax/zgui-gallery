use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::chooser::Mode;
use super::dialogs::Dialogs;
use super::files::ENTRIES;
use super::format::size;

/// The footer: saving, the name to save under; opening, a line about the selection, which
/// also says when a typed location names nothing. The file type filter sits at the end.
///
/// The line is always there and one line high, whatever it says, so an error appearing in
/// it moves nothing.
#[component]
pub fn ChooserFooter(dialogs: Dialogs, mode: Mode) -> impl IntoView {
    let chooser = dialogs.chooser;
    let name = Binding::controlled(
        Signal::derive_local(move || chooser.name.get()),
        move |text: String| chooser.name.set(text),
    );
    let filter = Binding::controlled(
        Signal::derive_local(move || chooser.filter.get()),
        move |filter: String| chooser.set_filter(filter),
    );
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if matches!(ev.key, Key::Named(NamedKey::Enter)) {
            dialogs.save();
            ev.prevent_default();
            ev.stop_propagation();
        }
    };
    let line = move || {
        if chooser.location_error.get() {
            return format!("Nothing is at “{}”", chooser.location.get().trim());
        }
        match chooser.selected.get() {
            Some(entry) if ENTRIES[entry].opens.is_some() => {
                format!("“{}” selected — Open goes into it", ENTRIES[entry].name)
            }
            Some(entry) => format!(
                "“{}” selected ({})",
                ENTRIES[entry].name,
                size(ENTRIES[entry].size)
            ),
            None => "Select a file, or press Ctrl+L to type its location".to_owned(),
        }
    };
    let error = move || chooser.location_error.get().then(|| "true".to_owned());

    view! {
        row(class = "sd-foot") {
            if move || mode == Mode::Save {
                row(class = "sd-foot__name", on:key_down = on_key) {
                    label(class = "sd-foot__label") {"Name"}
                    Input(
                        value = name,
                        node_ref = chooser.name_field,
                        label = "File name",
                        class = "sd-foot__input"
                    )
                }
            } else {
                text(class = "sd-foot__line", attr:data-error = error, a11y:live = zgui::vocab::Live::Polite) {{line}}
            }
            Select(value = filter) {
                SelectTrigger(size = SelectTriggerSize::Sm, label = "File type", class = "sd-foot__filter") {
                    SelectValue()
                }
                SelectContent {
                    SelectItem(value = "all") {"All Files"}
                    SelectItem(value = "documents") {"Documents"}
                    SelectItem(value = "images") {"Images"}
                }
            }
        }
    }
}
