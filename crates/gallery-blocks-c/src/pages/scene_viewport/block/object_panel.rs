use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::editor::Editor;
use super::material_section::MaterialSectionProps;
use super::model::Object;
use super::section::{PropProps, SectionProps};
use super::transform_section::TransformSectionProps;

/// Reads one number of the selected object.
pub fn get(editor: Editor, field: fn(&Object) -> f64) -> Option<f64> {
    editor.selected().map(|o| field(&o))
}

/// Changes the selected object; the field commits.
pub fn set(editor: Editor, change: impl FnOnce(&mut Object)) {
    if let Some(id) = editor.selected_id_untracked() {
        editor.edit(id, change);
    }
}

/// The selected object's properties: its name and visibility, its transform as scrubbable
/// fields, and its material.
#[component]
pub fn ObjectPanel(editor: Editor) -> impl IntoView {
    let off = Signal::derive_local(move || editor.selected_id().is_none());
    let visible = Binding::controlled(
        Signal::derive_local(move || editor.selected().is_some_and(|o| o.visible)),
        move |_: bool| {
            if let Some(id) = editor.selected_id_untracked() {
                editor.toggle_visible(id);
            }
        },
    );

    // The name field follows the selection until it is focused, and renames on Enter or when
    // the focus leaves it.
    let name = RwSignal::new_local(String::new());
    let editing = RwSignal::new_local(false);
    let follow = RenderEffect::new(move |_| {
        let current = editor.selected().map(|o| o.name).unwrap_or_default();
        if !editing.get_untracked() {
            name.set(current);
        }
    });
    on_cleanup_local(move || drop(follow));
    let apply = move || {
        if let Some(id) = editor.selected_id_untracked() {
            editor.rename(id, name.get_untracked());
        }
        name.set(editor.selected_name());
    };

    view! {
        column(class = "sv-panel") {
            Section(title = "Object") {
                Prop(label = "Name") {
                    Input(
                        value = name,
                        label = "Object name",
                        disabled = off,
                        class = "sv-name",
                        on:focus_in = move |_| editing.set(true),
                        on:focus_out = move |_| {
                            apply();
                            editing.set(false);
                        },
                        on:key_down = move |ev| match &ev.key {
                            Key::Named(NamedKey::Enter) => apply(),
                            Key::Named(NamedKey::Escape) => name.set(editor.selected_name()),
                            _ => {}
                        }
                    )
                }
                Prop(label = "Visible") {
                    row(class = "sv-switch-row") {
                        Switch(
                            checked = visible,
                            disabled = off,
                            size = SwitchSize::Sm,
                            a11y:label = "Visible in viewport"
                        )
                        text(class = "sv-switch-row__hint") {"In the viewport"}
                    }
                }
            }
            TransformSection(editor = editor)
            MaterialSection(editor = editor)
        }
    }
}
