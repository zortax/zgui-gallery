use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::editor_when::EditorWhenProps;
use super::model::{Cal, Event, NEW_TITLE};
use super::planner::Planner;

/// The fields of one event. Each writes straight into the event, so the grid behind shows the
/// new title or colour as it is typed or chosen; closing the editor makes the whole edit one
/// step that Ctrl+Z takes back.
#[component]
pub fn EditorForm(planner: Planner, id: u32) -> impl IntoView {
    let title_field = NodeRef::new();
    // A new event's title is chosen as the editor opens, so typing replaces it.
    let fresh = planner.read(id, |e| e.title == NEW_TITLE).unwrap_or(false);
    let pick_title = RenderEffect::new(move |_| {
        if fresh && title_field.get().is_some() {
            title_field.focus();
            title_field.set_selection(0..NEW_TITLE.len());
        }
    });
    on_cleanup_local(move || drop(pick_title));
    let text = move |pick: fn(&Event) -> &String, put: fn(&mut Event, String)| {
        Binding::controlled(
            Signal::derive_local(move || planner.read(id, |e| pick(e).clone()).unwrap_or_default()),
            move |value: String| planner.amend(id, |e| put(e, value)),
        )
    };
    let title = text(|e| &e.title, |e, v| e.title = v);
    let location = text(|e| &e.location, |e, v| e.location = v);
    let notes = text(|e| &e.notes, |e, v| e.notes = v);
    let cal = Binding::controlled(
        Signal::derive_local(move || {
            planner
                .read(id, |e| e.cal.key().to_owned())
                .unwrap_or_default()
        }),
        move |key: String| planner.amend(id, |e| e.cal = Cal::from_key(&key)),
    );
    let dot = move || planner.read(id, |e| e.cal.key().to_owned());

    view! {
        column(class = "wcal-editor__form") {
            Input(node_ref = title_field, value = title, label = "Title", placeholder = "Title", class = "wcal-editor__title")
            EditorWhen(planner = planner, id = id)
            row(class = "wcal-editor__row") {
                box(class = "wcal-editor__icon", attr:data-cal = dot) {
                    box(class = "wcal-editor__swatch")
                }
                Select(value = cal) {
                    SelectTrigger(size = SelectTriggerSize::Sm, label = "Calendar", class = "wcal-editor__cal") {
                        SelectValue()
                    }
                    SelectContent { CalendarItems() }
                }
            }
            row(class = "wcal-editor__row") {
                box(class = "wcal-editor__icon") {
                    Lucide(icon = lucide::MAP_PIN, size = IconSize::Sm)
                }
                Input(value = location, label = "Location", placeholder = "Add location", class = "wcal-editor__field")
            }
            row(class = "wcal-editor__row wcal-editor__row--top") {
                box(class = "wcal-editor__icon") {
                    Lucide(icon = lucide::STICKY_NOTE, size = IconSize::Sm)
                }
                Textarea(value = notes, label = "Notes", placeholder = "Add notes", class = "wcal-editor__notes")
            }
            row(class = "wcal-editor__actions") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "wcal-editor__delete",
                    on:click = move |_| planner.delete(id)
                ) {
                    Lucide(icon = lucide::TRASH_2, size = IconSize::Sm)
                    "Delete"
                }
                spacer()
                PopoverClose(variant = ButtonVariant::Default, size = ButtonSize::Sm) {"Done"}
            }
        }
    }
}

/// The calendars to move the event to, each with its colour. Select content is rebuilt each
/// time it opens, so its items are built by a component of their own.
#[component]
fn CalendarItems() -> impl IntoView {
    Cal::ALL
        .into_iter()
        .map(|cal| {
            view! {
                SelectItem(value = cal.key(), text = cal.label()) {
                    row(class = "wcal-cal-item", attr:data-cal = {Some(cal.key().to_owned())}) {
                        box(class = "wcal-cal-item__dot")
                        text {{cal.label()}}
                    }
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>()
}
