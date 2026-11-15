use zgui::prelude::*;
use zgui::{component, view};

use super::file_editor::FileEditorProps;
use super::file_tab::FileTabProps;
use super::session::Session;
use super::sources::FileId;
use super::stop_banner::StopBannerProps;

/// The program's files: a tab strip that follows the selected frame, the reserved stop strip,
/// and one editor per file.
///
/// The four editors are mounted together and stacked in one cell; the shown one fades in. Each
/// keeps its scroll position and its decorations while another file is in front.
#[component]
pub fn EditorPane(session: Session) -> impl IntoView {
    view! {
        column(class = "dbg-editor-pane") {
            row(class = "dbg-tabs", a11y:role = {Role::TabList}, a11y:label = "Open files") {
                {FileId::ALL.map(|file| view! { FileTab(session = session, file = file) }.into_view()).into_iter().collect::<Vec<_>>()}
            }
            StopBanner(session = session)
            box(class = "dbg-files") {
                {FileId::ALL.map(|file| view! { FileEditor(session = session, file = file) }.into_view()).into_iter().collect::<Vec<_>>()}
            }
        }
    }
}
