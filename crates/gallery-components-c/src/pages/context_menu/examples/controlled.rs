use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ContextMenuControlled() -> impl IntoView {
    install_stylesheet(
        "example-context-menu-controlled",
        include_str!("controlled.css"),
    );
    let open = RwSignal::new_local(false);
    let log = RwSignal::new_local(Vec::<String>::new());
    let record = move |line: String| {
        log.update(|log| {
            log.insert(0, line);
            log.truncate(4);
        });
    };

    view! {
        row(class = "doc-row") {
            ContextMenu(
                open = open,
                on_open_change = UnsyncCallback::new(move |open: bool| {
                    record(format!("on_open_change({open})"));
                })
            ) {
                ContextMenuTrigger {
                    box(class = "context-target") {"Right-click here"}
                }
                ContextMenuContent {
                    MenuItem(on_select = UnsyncCallback::new(move |()| record("Copy".into()))) {
                        "Copy"
                    }
                    MenuItem(on_select = UnsyncCallback::new(move |()| record("Cut".into()))) {
                        "Cut"
                    }
                }
            }
            column(class = "context-log") {
                Badge(variant = BadgeVariant::Secondary) {
                    {move || if open.get() { "open" } else { "closed" }}
                }
                {move || {
                    log.get()
                        .into_iter()
                        .map(|line| {
                            view! { text(class = "context-log__line") {{line}} }.into_view()
                        })
                        .collect::<Vec<_>>()
                }}
            }
        }
    }
}
