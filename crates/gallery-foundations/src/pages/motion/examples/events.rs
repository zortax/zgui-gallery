use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn TransitionEvents() -> impl IntoView {
    install_stylesheet("example-motion-events", include_str!("events.css"));
    let open = RwSignal::new(false);
    let log = RwSignal::new(Vec::<String>::new());
    let panel = NodeRef::new();

    let record = move |line: String| {
        log.update(|lines| {
            lines.insert(0, line);
            lines.truncate(5);
        });
    };

    view! {
        row(class = "events") {
            column(class = "events__stage") {
                Button(size = ButtonSize::Sm, on:click = move |_| open.update(|o| *o = !*o)) {
                    {move || if open.get() { "Collapse" } else { "Expand" }}
                }
                box(
                    class = "events__panel",
                    class:open = open,
                    node_ref = panel,
                    on:transition_start = move |ev| {
                        record(format!("start  {}", ev.property.as_str()));
                    },
                    on:transition_end = move |ev| {
                        // Several properties transition; `running_animations` says when the
                        // last one has arrived.
                        let left = panel.running_animations();
                        let ms = ev.elapsed.as_millis();
                        record(format!("end    {} · {ms} ms · {left} left", ev.property.as_str()));
                    }
                )
            }
            column(class = "events__log") {
                {move || {
                    log.get()
                        .into_iter()
                        .map(|line| view! { text(class = "events__line") {{line}} }.into_view())
                        .collect::<Vec<_>>()
                }}
            }
        }
    }
}
