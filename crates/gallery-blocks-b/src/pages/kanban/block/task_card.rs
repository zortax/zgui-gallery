use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::board::{Board, Drag};
use super::card_menu::CardMenuProps;
use super::data::{Label, Task};
use super::person_avatar::PersonAvatarProps;
use super::priority_mark::PriorityMarkProps;

/// How far the pointer travels before a press becomes a drag, in CSS pixels.
const DRAG_START: f32 = 4.0;

/// One card. It takes focus, moves a column with Shift+←/→, and can be dragged.
#[component]
pub fn TaskCard(board: Board, task: Task) -> impl IntoView {
    let id = task.id;
    let node = NodeRef::new();

    // A card moved by the keyboard is rebuilt in its new column, and takes the focus back
    // there as soon as it exists.
    let refocus = RenderEffect::new(move |_| {
        if node.get().is_some() && board.focus.get_untracked() == Some(id) {
            node.focus();
            node.scroll_to(ScrollTarget::IntoView, ScrollBehavior::Smooth);
            board.focus.set(None);
        }
    });
    on_cleanup_local(move || drop(refocus));

    // The press that may become a drag: where it started, in window coordinates.
    let press = StoredValue::new_local(None::<(f32, f32)>);
    let dragging = move || board.drag.with(|d| d.as_ref().is_some_and(|d| d.id == id));
    let title = task.title.clone();

    let labels = (!task.labels.is_empty()).then(|| {
        let badges = task
            .labels
            .iter()
            .map(|label| label_badge(*label))
            .collect::<Vec<_>>();
        view! { row(class = "kanban-card__labels") {{badges}} }.into_view()
    });
    let overdue = task.overdue.then(|| "true".to_owned());
    let due = task.due.map(|due| {
        view! {
            row(class = "kanban-card__due", attr:data-overdue = overdue) {
                Lucide(icon = lucide::CALENDAR, size = IconSize::Sm)
                text {{due}}
            }
        }
        .into_view()
    });
    let comments = (task.comments > 0).then(|| {
        view! {
            row(class = "kanban-card__comments") {
                Lucide(icon = lucide::MESSAGE_SQUARE, size = IconSize::Sm)
                text {{task.comments.to_string()}}
            }
        }
        .into_view()
    });
    let priority = view! { PriorityMark(priority = task.priority) }.into_view();
    let assignee = task
        .assignee
        .map(|person| view! { PersonAvatar(person = person) }.into_view());

    view! {
        column(
            node_ref = node,
            class = "kanban-card",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Group},
            a11y:label = task.title.clone(),
            a11y:description = "Shift+Left or Shift+Right moves the card",
            attr:data-dragging = move || dragging().then(|| "true".to_owned()),
            on:key_down = move |ev| {
                if !ev.modifiers.shift() {
                    return;
                }
                let by = match &ev.key {
                    Key::Named(NamedKey::ArrowLeft) => -1,
                    Key::Named(NamedKey::ArrowRight) => 1,
                    _ => return,
                };
                ev.prevent_default();
                ev.stop_propagation();
                board.shift(id, by);
            },
            on:pointer_down = move |ev| {
                if ev.primary {
                    press.set_value(Some((ev.position.x.0, ev.position.y.0)));
                }
            },
            on:pointer_move = move |ev| {
                let Some((x0, y0)) = press.get_value() else { return };
                let (x, y) = (ev.position.x.0, ev.position.y.0);
                if board.drag.with_untracked(Option::is_none) {
                    if (x - x0).abs() + (y - y0).abs() < DRAG_START {
                        return;
                    }
                    ev.capture_pointer();
                }
                let (left, top) = board.local(x, y);
                board.drag.set(Some(Drag {
                    id,
                    title: title.clone(),
                    x: left,
                    y: top,
                    over: board.column_at(x, y),
                }));
            },
            on:pointer_up = move |ev| {
                press.set_value(None);
                if let Some(drag) = board.drag.get_untracked() {
                    ev.release_pointer();
                    board.drag.set(None);
                    if let Some(stage) = drag.over {
                        board.move_to(id, stage);
                    }
                }
            },
            on:pointer_cancel = move |ev| {
                press.set_value(None);
                board.drag.set(None);
                ev.release_pointer();
            }
        ) {
            row(class = "kanban-card__top") {
                text(class = "kanban-card__code") {{task.code.clone()}}
                spacer()
                CardMenu(board = board, id = id, stage = task.stage)
            }
            text(class = "kanban-card__title") {{task.title.clone()}}
            {labels}
            row(class = "kanban-card__footer") {
                {priority}
                {due}
                {comments}
                box(class = "kanban-card__assignee") {{assignee}}
            }
        }
    }
}

/// A label as a small outlined badge with a dot of its colour.
fn label_badge(label: Label) -> impl View {
    view! {
        Badge(
            variant = BadgeVariant::Outline,
            class = "kanban-label",
            attr:data-tone = Some(label.tone.to_string())
        ) {
            box(class = "kanban-label__dot")
            text {{label.name}}
        }
    }
    .into_view()
}
