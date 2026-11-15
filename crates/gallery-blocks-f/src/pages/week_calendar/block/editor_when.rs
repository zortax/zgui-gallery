use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::planner::Planner;
use super::time::{hm, monday_of, month_short, parse_hm, weekday_short};

/// When the event is: its day of the week, and its start and end typed as times. A time that
/// cannot be read leaves the event alone and says why on a line that is always there.
#[component]
pub fn EditorWhen(planner: Planner, id: u32) -> impl IntoView {
    let hint = RwSignal::new_local(None::<&'static str>);
    let day = Binding::controlled(
        Signal::derive_local(move || planner.read(id, |e| e.day.to_iso()).unwrap_or_default()),
        move |iso: String| {
            if let Some(day) = Date::from_iso(&iso) {
                planner.amend(id, |e| e.day = day);
                if !planner.days_untracked().contains(&day) {
                    planner.focus.set(day);
                }
            }
        },
    );
    let monday = planner
        .event(Some(id))
        .map_or_else(|| planner.focus.get_untracked(), |e| monday_of(e.day));

    view! {
        row(class = "wcal-editor__row") {
            box(class = "wcal-editor__icon") {
                Lucide(icon = lucide::CLOCK, size = IconSize::Sm)
            }
            Select(value = day) {
                SelectTrigger(size = SelectTriggerSize::Sm, label = "Day", class = "wcal-editor__day") {
                    SelectValue()
                }
                SelectContent { DayItems(monday = monday) }
            }
            TimeField(planner = planner, id = id, end = false, hint = hint)
            text(class = "wcal-editor__dash") {"–"}
            TimeField(planner = planner, id = id, end = true, hint = hint)
        }
        text(
            class = "wcal-editor__hint",
            attr:data-shown = move || hint.get().map(|_| "true".to_owned())
        ) {
            {move || hint.get().unwrap_or("")}
        }
    }
}

/// A start or an end time. What is typed stays as typed until Enter or leaving the field; then
/// it is read, and either moves the event (a new start keeps the event's length) or is refused.
#[component]
fn TimeField(
    planner: Planner,
    id: u32,
    end: bool,
    hint: RwSignal<Option<&'static str>, LocalStorage>,
) -> impl IntoView {
    let draft = RwSignal::new_local(String::new());
    // The field shows the event's time again whenever the event's time changes.
    let follow = RenderEffect::new(move |_| {
        let minute = planner.read(id, |e| if end { e.end } else { e.start });
        if let Some(minute) = minute {
            draft.set(hm(minute));
        }
    });
    on_cleanup_local(move || drop(follow));

    let commit = move || {
        let Some(event) = planner.event(Some(id)) else {
            return;
        };
        let typed = draft.get_untracked();
        let result = match parse_hm(&typed) {
            None => Err("Type a time like 09:30."),
            Some(at) if end && at <= event.start => Err("An event has to end after it starts."),
            Some(at) if !end && at + event.length() > 1440 => Err("That would run past midnight."),
            Some(at) => Ok(at),
        };
        match result {
            Ok(at) => {
                hint.set(None);
                planner.amend(id, |e| {
                    if end {
                        e.end = at;
                    } else {
                        let length = e.length();
                        e.start = at;
                        e.end = at + length;
                    }
                });
                draft.set(hm(at));
            }
            Err(why) => hint.set(Some(why)),
        }
    };

    view! {
        Input(
            value = draft,
            label = if end { "Ends" } else { "Starts" },
            class = "wcal-editor__time",
            on:key_down = move |ev| {
                if ev.key == Key::Named(NamedKey::Enter) {
                    ev.prevent_default();
                    commit();
                }
            },
            on:focus_out = move |_| commit()
        )
    }
}

/// The seven days of the event's week. Select content is rebuilt each time it opens, so its
/// items are built by a component of their own.
#[component]
fn DayItems(monday: Date) -> impl IntoView {
    (0..7)
        .map(|d| {
            let day = monday.add_days(d);
            let label = format!(
                "{} {} {}",
                weekday_short(day.weekday()),
                day.day(),
                month_short(day)
            );
            view! { SelectItem(value = day.to_iso()) {{label}} }.into_view()
        })
        .collect::<Vec<_>>()
}
