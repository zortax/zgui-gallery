use zgui::prelude::*;
use zgui::{component, view};

use super::checkerboard::CheckerboardProps;
use super::lab::Lab;
use super::rename_field::RenameFieldProps;
use super::swatch_menu::SwatchMenuProps;

/// Every row is this tall, so a row's place is its index times this.
pub const ROW: f64 = 34.0;

/// One swatch of the library. The row is placed by a transform from its index, so when a
/// swatch is added, duplicated or deleted the rows below slide to their new places.
#[component]
pub fn SwatchRow(lab: Lab, id: u32) -> impl IntoView {
    let node = NodeRef::new();
    let swatch = move || lab.swatch(id);
    let paint = move || swatch().map(|s| s.paint);
    let name = move || swatch().map(|s| s.name).unwrap_or_default();
    let selected = move || lab.selected.get() == Some(id);
    let renaming = move || lab.renaming.get() == Some(id);
    let place = move || Some(format!("translateY({}px)", lab.index_of(id) as f64 * ROW));
    // Read once, as the rename field opens with it; typing must not rebuild the field.
    let name_now = move || {
        lab.library.with_untracked(|library| {
            library
                .iter()
                .find(|s| s.id == id)
                .map(|s| s.name.clone())
                .unwrap_or_default()
        })
    };
    let value = move || {
        paint()
            .map(|p| p.format_short(lab.format.get()))
            .unwrap_or_default()
    };

    view! {
        SwatchMenu(lab = lab, id = id, style:transform = place) {
            control(
                node_ref = node,
                class = "lab-swatch",
                tabindex = Focus::Sequential,
                attr:data-selected = move || selected().then(|| "true".to_owned()),
                attr:data-renaming = move || renaming().then(|| "true".to_owned()),
                a11y:role = {Role::ListItem},
                a11y:label = move || name(),
                a11y:selected = move || selected(),
                on:click = move |_| lab.apply(id),
                on:pointer_down = move |ev| {
                    // A secondary press selects too, so the menu acts on what it points at.
                    if ev.button == Some(PointerButton::Secondary) {
                        lab.selected.set(Some(id));
                    }
                },
                on:key_down = move |ev| {
                    match &ev.key {
                        Key::Named(NamedKey::Enter) => lab.apply(id),
                        Key::Named(NamedKey::F2) => lab.renaming.set(Some(id)),
                        Key::Named(NamedKey::Delete) => lab.delete(id),
                        Key::Character(c) if ev.modifiers.control() && c.as_str() == "d" => {
                            lab.duplicate(id);
                        }
                        _ => return,
                    }
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            ) {
                stack(class = "lab-swatch__chip") {
                    Checkerboard()
                    box(
                        class = "lab-swatch__paint",
                        style:background-color = move || paint().map(|p| p.css())
                    )
                }
                text(class = "lab-swatch__name") {{move || name()}}
                text(class = "lab-swatch__value") {{move || value()}}
                // The field is laid over the name and the value rather than replacing them, so
                // the row keeps its layout while it is renamed.
                if move || renaming() {
                    RenameField(lab = lab, id = id, name = name_now())
                } else {}
            }
        }
    }
}
