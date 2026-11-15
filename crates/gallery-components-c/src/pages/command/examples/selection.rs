use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const TIMEZONES: &[(&str, &str)] = &[
    ("europe/lisbon", "Lisbon (UTC+0)"),
    ("europe/berlin", "Berlin (UTC+1)"),
    ("asia/tokyo", "Tokyo (UTC+9)"),
    ("america/new_york", "New York (UTC−5)"),
    ("america/los_angeles", "Los Angeles (UTC−8)"),
];

#[component]
pub fn CommandSelection() -> impl IntoView {
    install_stylesheet("example-command", include_str!("command.css"));
    // The chosen value, shared with the palette. on_change hears every choice too.
    let zone = RwSignal::new_local("europe/berlin".to_owned());
    let changes = RwSignal::new_local(0_u32);

    let items = TIMEZONES
        .iter()
        .map(|&(value, label)| view! { CommandItem(value = value, text = label) {{label}} })
        .map(IntoView::into_view)
        .collect::<Vec<_>>();

    view! {
        column(class = "doc-stack command-stack") {
            Command(
                value = zone,
                on_change = UnsyncCallback::new(move |_: String| changes.update(|n| *n += 1)),
                class = "command-card"
            ) {
                CommandInput(placeholder = "Search time zones…", label = "Time zone")
                CommandList(label = "Time zones") {
                    {items}
                    CommandEmpty {"No time zone found."}
                }
            }
            row(class = "doc-row") {
                Badge(variant = BadgeVariant::Secondary) {{move || zone.get()}}
                Badge(variant = BadgeVariant::Outline) {
                    {move || format!("on_change: {}", changes.get())}
                }
            }
        }
    }
}
