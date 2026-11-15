use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{App, NOTES};
use super::inbox::{Inbox, Item};
use super::notification_heading::NotificationHeadingProps;
use super::notification_row::NotificationRowProps;
use super::shell::Shell;

/// The dismiss buttons of the headings and the notifications. Dismissing one hands the focus
/// to the item that takes its place, so the keyboard stays in the list.
#[derive(Copy, Clone)]
pub struct DismissButtons {
    headings: [NodeRef; App::ALL.len()],
    notes: [NodeRef; NOTES.len()],
}

impl DismissButtons {
    fn new() -> Self {
        Self {
            headings: [(); App::ALL.len()].map(|()| NodeRef::new()),
            notes: [(); NOTES.len()].map(|()| NodeRef::new()),
        }
    }

    pub fn of(self, item: Item) -> NodeRef {
        match item {
            Item::Heading(app) => self.headings[app as usize],
            Item::Note(index) => self.notes[index],
        }
    }

    pub fn dismiss(self, inbox: Inbox, item: Item) {
        if let Some(next) = inbox.dismiss(item) {
            self.of(next).focus();
        }
    }
}

/// The notifications, in the space the flyout has left, grouped by app, with Clear All.
///
/// Every notification and every app heading is mounted once and placed with `translateY`, so a
/// dismissed one fades where it was while the ones under it slide up, and the list's height
/// follows them. Each app's heading comes before its notifications, so Tab reads the list in
/// the order it is drawn. The region scrolls with `overflow-y: scroll`, which keeps its gutter, so a short
/// list is as wide as a long one.
#[component]
pub fn NotificationList(shell: Shell) -> impl IntoView {
    let inbox = shell.inbox;
    let height = move || Some(format!("{}px", inbox.layout().height));
    let empty = move || inbox.count() == 0;
    let flag = |on: bool| Some(on.to_string());
    let buttons = DismissButtons::new();
    let notes_of = |app: App| {
        (0..NOTES.len())
            .filter(|i| NOTES[*i].app == app)
            .collect::<Vec<_>>()
    };

    view! {
        column(class = "qs-notes", a11y:role = {Role::Region}, a11y:label = "Notifications") {
            row(class = "qs-notes__head") {
                text(class = "qs-notes__title") {"Notifications"}
                row(class = "qs-notes__silenced", attr:data-shown = move || flag(shell.dnd.get())) {
                    Lucide(icon = lucide::BELL_OFF)
                    text {"Silenced"}
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Xs,
                    class = "qs-notes__clear",
                    disabled = Signal::derive_local(empty),
                    on:click = move |_| inbox.clear()
                ) {
                    "Clear All"
                }
            }
            box(class = "qs-notes__body") {
                box(class = "qs-notes__scroll") {
                    box(class = "qs-notes__rows", style:height = height) {
                        for app in move || App::ALL.to_vec(), key = |app: &App| *app {
                            NotificationHeading(shell = shell, app = app, buttons = buttons)
                            for index in move || notes_of(app), key = |i: &usize| *i {
                                NotificationRow(shell = shell, index = index, buttons = buttons)
                            }
                        }
                    }
                }
                column(class = "qs-notes__empty", attr:data-shown = move || flag(empty())) {
                    Lucide(icon = lucide::BELL)
                    text {"No Notifications"}
                }
            }
        }
    }
}
