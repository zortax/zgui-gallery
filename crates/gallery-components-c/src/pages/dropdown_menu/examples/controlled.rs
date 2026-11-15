use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn DropdownMenuControlled() -> impl IntoView {
    let open = RwSignal::new_local(false);
    let last = RwSignal::new_local(String::from("nothing yet"));
    let zoom = RwSignal::new_local(100_u32);

    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                DropdownMenu(
                    open = open,
                    on_open_change = UnsyncCallback::new(move |open: bool| {
                        last.set(format!("on_open_change({open})"));
                    })
                ) {
                    DropdownMenuTrigger(
                        variant = ButtonVariant::Outline,
                        class = "dropdown-ctl-trigger"
                    ) {
                        {move || format!("Zoom {}%", zoom.get())}
                    }
                    DropdownMenuContent {
                        // Stays open, so the zoom can be stepped several times.
                        MenuItem(
                            close_on_select = false,
                            shortcut = "Ctrl +",
                            on_select = UnsyncCallback::new(move |()| {
                                zoom.update(|zoom| *zoom = (*zoom + 10).min(200));
                            })
                        ) {
                            "Zoom in"
                        }
                        MenuItem(
                            close_on_select = false,
                            shortcut = "Ctrl −",
                            on_select = UnsyncCallback::new(move |()| {
                                zoom.update(|zoom| *zoom = zoom.saturating_sub(10).max(50));
                            })
                        ) {
                            "Zoom out"
                        }
                        MenuSeparator()
                        MenuItem(
                            shortcut = "Ctrl 0",
                            on_select = UnsyncCallback::new(move |()| zoom.set(100))
                        ) {
                            "Actual size"
                        }
                    }
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    class = "dropdown-ctl-open",
                    on:click = move |_| open.set(true)
                ) {
                    "Open from outside"
                }
            }
            Badge(variant = BadgeVariant::Outline) {{move || last.get()}}
        }
    }
}
