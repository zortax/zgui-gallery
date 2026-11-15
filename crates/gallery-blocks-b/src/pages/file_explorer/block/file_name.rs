use zgui::prelude::*;
use zgui::{component, view};

use super::files::Files;
use super::rename_field::RenameFieldProps;

/// An entry's name, and while it is being renamed, a field over it in the same cell. The
/// name stays underneath, hidden, so the cell keeps its size and the field is exactly the
/// name's box: renaming moves nothing around it.
#[component]
pub fn FileName(files: Files, id: u32, name: String) -> impl IntoView {
    let editing = move || files.renaming.get() == Some(id);
    let shown = name.clone();

    view! {
        stack(
            class = "explorer-item__name-slot",
            attr:data-editing = move || editing().then(|| "true".to_owned())
        ) {
            text(class = "explorer-item__name") {{shown.clone()}}
            if move || editing() {
                RenameField(files = files, id = id, name = name.clone())
            } else {}
        }
    }
}
