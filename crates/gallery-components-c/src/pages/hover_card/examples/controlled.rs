use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn HoverCardControlled() -> impl IntoView {
    install_stylesheet("example-hover-card", include_str!("hover.css"));
    let open = RwSignal::new_local(false);
    let changes = RwSignal::new_local(0_u32);

    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                HoverCard(
                    open = open,
                    on_open_change = UnsyncCallback::new(move |_open: bool| {
                        changes.update(|count| *count += 1);
                    })
                ) {
                    HoverCardTrigger(class = "hover-link") {text {"Olivia Martin"}}
                    HoverCardContent {
                        row(class = "hover-profile") {
                            Avatar(label = "Olivia Martin") {"OM"}
                            column(class = "hover-profile__body") {
                                text(class = "hover-profile__name") {"Olivia Martin"}
                                text(class = "hover-profile__bio") {"Design lead · Lisbon"}
                            }
                        }
                    }
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    class = "hover-ctl-toggle",
                    on:click = move |_| open.update(|open| *open = !*open)
                ) {
                    {move || if open.get() { "Hide preview" } else { "Show preview" }}
                }
            }
            Badge(variant = BadgeVariant::Outline) {
                {move || format!("on_open_change: {}", changes.get())}
            }
        }
    }
}
