use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::console_view::ConsoleViewProps;
use super::output_view::OutputViewProps;
use super::session::Session;

/// The panel under the editor: the debug console and the build output.
///
/// Both views stay mounted in one grid cell and cross-fade, so the console keeps its scroll
/// position and its prompt while the output is in front.
#[component]
pub fn BottomPanel(session: Session) -> impl IntoView {
    let tab = RwSignal::new_local("console".to_owned());
    let console = session.console;
    let empty = Signal::derive_local(move || console.lines.with(Vec::is_empty));

    view! {
        Tabs(value = tab, class = "dbg-panel", label = "Panel") {
            row(class = "dbg-panel__head") {
                TabsList(variant = TabsListVariant::Line, class = "dbg-panel__tabs") {
                    TabsTrigger(value = "console", class = "dbg-panel__tab") {
                        Lucide(icon = lucide::SQUARE_TERMINAL)
                        "Debug Console"
                    }
                    TabsTrigger(value = "output", class = "dbg-panel__tab") {
                        Lucide(icon = lucide::LIST_TREE)
                        "Output"
                    }
                }
                spacer()
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    class = "dbg-panel__clear",
                    disabled = empty,
                    a11y:label = "Clear console",
                    on:click = move |_| console.clear()
                ) {
                    Lucide(icon = lucide::BAN)
                }
            }
            box(class = "dbg-panel__views") {
                TabsContent(value = "console", keep_mounted = true, class = "dbg-view") {
                    ConsoleView(session = session)
                }
                TabsContent(value = "output", keep_mounted = true, class = "dbg-view") {
                    OutputView()
                }
            }
        }
    }
}
