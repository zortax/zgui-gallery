use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::annotation::Mark;
use super::reader::{Reader, flag};

/// The height of one row of the annotations list, in CSS pixels.
pub const ROW: f32 = 60.0;

/// One annotation in the list: what it says, who made it and when, on which page, and a button
/// that removes it. The button is always laid out and only shows on the hovered or selected row,
/// so the text beside it never narrows.
#[component]
pub fn AnnotationRow(reader: Reader, id: u32, index: Signal<usize, LocalStorage>) -> impl IntoView {
    let node = NodeRef::new();
    let selected = move || reader.selected.get() == Some(id);
    reader.note_item.track(node, selected);
    let annotation = move || reader.annotation(id);
    let summary = move || annotation().map(|a| reader.summary(&a)).unwrap_or_default();
    let meta = move || {
        annotation()
            .map(|a| format!("{} · {}", a.author, a.when))
            .unwrap_or_default()
    };
    let page = move || {
        annotation()
            .map(|a| format!("p. {}", a.page + 1))
            .unwrap_or_default()
    };
    // A note's icon is a yellow sticky note; a highlight's is in its ink.
    let ink = move || {
        annotation().map(|a| match a.mark {
            Mark::Highlight { ink, .. } => ink.key().to_owned(),
            Mark::Note { .. } => "yellow".to_owned(),
        })
    };
    // A highlight stays a highlight and a note a note, so the icon is chosen once.
    let icon = if reader
        .annotations
        .with_untracked(|all| all.iter().any(|a| a.id == id && a.is_note()))
    {
        lucide::STICKY_NOTE
    } else {
        lucide::HIGHLIGHTER
    };

    view! {
        row(
            class = "reader-annot",
            node_ref = node,
            a11y:role = {Role::ListBoxOption},
            a11y:label = summary,
            a11y:selected = selected,
            attr:data-selected = move || flag(selected()),
            style:transform = move || Some(format!("translateY({}px)", index.get() as f32 * ROW)),
            on:click = move |_| reader.jump_to_annotation(id)
        ) {
            box(class = "reader-annot__icon", attr:data-ink = ink) {
                Lucide(icon = icon, size = IconSize::Sm)
            }
            column(class = "reader-annot__text") {
                box(class = "reader-annot__summary") {{summary}}
                row(class = "reader-annot__meta") {
                    text(class = "reader-annot__by") {{meta}}
                    text(class = "reader-annot__page") {{page}}
                }
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                class = "reader-annot__delete",
                // The list is the tab stop, and Delete removes the selected row from the keys.
                attr:tabindex = Focus::Programmatic.as_str(),
                a11y:label = "Delete annotation",
                on:click = move |ev| {
                    ev.stop_propagation();
                    reader.delete_annotation(id);
                }
            ) {
                Lucide(icon = lucide::TRASH_2, size = IconSize::Sm)
            }
        }
    }
}
