use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::debug_controls::DebugControlsProps;
use super::session::Session;

/// The program, the debug controls, and the launch configuration and thread.
#[component]
pub fn Toolbar(session: Session) -> impl IntoView {
    view! {
        row(class = "dbg-toolbar") {
            row(class = "dbg-brand") {
                box(class = "dbg-brand__icon") { Lucide(icon = lucide::BUG) }
                column(class = "dbg-brand__text") {
                    text(class = "dbg-brand__name") {"calc"}
                    text(class = "dbg-brand__path") {"~/calc · target/debug/calc"}
                }
            }
            Separator(orientation = SeparatorOrientation::Vertical, class = "dbg-toolbar__rule")
            DebugControls(session = session)
            spacer()
            row(class = "dbg-launch") {
                Lucide(icon = lucide::FILE_COG)
                text(class = "dbg-launch__name") {"Debug calc"}
                text(class = "dbg-launch__kind") {"lldb"}
            }
            row(class = "dbg-thread") {
                Lucide(icon = lucide::LAYERS)
                text {"Thread 1 · main"}
            }
        }
    }
}
