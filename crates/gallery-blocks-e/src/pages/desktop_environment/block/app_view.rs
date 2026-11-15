use zgui::prelude::*;
use zgui::{component, view};

use super::about_app::AboutAppProps;
use super::apps::App;
use super::calculator_app::CalculatorAppProps;
use super::desktop::Desktop;
use super::files_app::FilesAppProps;
use super::notes_app::NotesAppProps;
use super::settings_app::SettingsAppProps;
use super::terminal_app::TerminalAppProps;

/// What runs inside a window.
#[component]
pub fn AppView(desktop: Desktop, app: App) -> impl IntoView {
    match app {
        App::Files => AnyView::new(view! { FilesApp(desktop = desktop) }),
        App::Terminal => AnyView::new(view! { TerminalApp(desktop = desktop) }),
        App::Notes => AnyView::new(view! { NotesApp(desktop = desktop) }),
        App::Calculator => AnyView::new(view! { CalculatorApp(desktop = desktop) }),
        App::Settings => AnyView::new(view! { SettingsApp(desktop = desktop) }),
        App::About => AnyView::new(view! { AboutApp(desktop = desktop) }),
    }
}
