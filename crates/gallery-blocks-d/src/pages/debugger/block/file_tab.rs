use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::session::Session;
use super::sources::FileId;

/// One tab of the editor's strip. The tab whose file the selected frame stands in carries an
/// arrow, in a slot the tab always reserves for it.
#[component]
pub fn FileTab(session: Session, file: FileId) -> impl IntoView {
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let active = move || session.shown.get() == file;
    let here = move || {
        session.paused()
            && session
                .selected_frame()
                .and_then(|f| f.at)
                .is_some_and(|(f, _)| f == file)
    };

    view! {
        control(
            class = "dbg-tab",
            tabindex = Focus::Sequential,
            attr:data-active = move || on(active()),
            attr:data-here = move || on(here()),
            a11y:role = {Role::Tab},
            a11y:label = file.path(),
            a11y:selected = move || active(),
            on:click = move |_| session.shown.set(file)
        ) {
            Lucide(icon = lucide::FILE_CODE, size = IconSize::Sm, class = "dbg-tab__icon")
            text(class = "dbg-tab__name") {{file.name()}}
            box(class = "dbg-tab__here") {
                Lucide(icon = lucide::ARROW_RIGHT, size = IconSize::Sm)
            }
        }
    }
}
