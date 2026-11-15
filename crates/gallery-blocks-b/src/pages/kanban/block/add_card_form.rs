use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::board::Board;
use super::data::Stage;

/// A title field with Add and Cancel. Enter adds the card and keeps the form open for the
/// next one; Escape closes it. The form stays mounted while folded away, so it takes the caret
/// each time its column's form opens and starts empty again when it closes.
#[component]
pub fn AddCardForm(board: Board, stage: Stage) -> impl IntoView {
    let title = RwSignal::new_local(String::new());
    let field = NodeRef::new();

    // The form opens with the caret in the field, and closes with the field emptied.
    let focus = RenderEffect::new(move |_| {
        if board.adding.get() == Some(stage) {
            if field.get().is_some() {
                field.focus();
            }
        } else {
            title.set(String::new());
        }
    });
    on_cleanup_local(move || drop(focus));

    let close = move || board.adding.set(None);
    let submit = move || {
        let text = title.get_untracked().trim().to_owned();
        if !text.is_empty() {
            board.add(stage, text);
            title.set(String::new());
        }
    };

    view! {
        column(class = "kanban-add") {
            Input(
                node_ref = field,
                value = title,
                placeholder = "What needs doing?",
                label = "Card title",
                on:key_down = move |ev| match &ev.key {
                    Key::Named(NamedKey::Enter) => {
                        ev.prevent_default();
                        submit();
                    }
                    Key::Named(NamedKey::Escape) => {
                        ev.stop_propagation();
                        close();
                    }
                    _ => {}
                }
            )
            row(class = "kanban-add__actions") {
                Button(size = ButtonSize::Sm, on:click = move |_| submit()) {"Add card"}
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "Cancel",
                    on:click = move |_| close()
                ) {
                    Lucide(icon = lucide::X)
                }
            }
        }
    }
}
