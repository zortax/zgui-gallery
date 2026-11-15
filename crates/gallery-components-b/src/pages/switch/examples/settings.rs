use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("settings.css");

#[component]
pub fn SwitchSettings() -> impl IntoView {
    install_stylesheet("example-switch-settings", CSS);
    let push = RwSignal::new_local(true);
    let email = RwSignal::new_local(true);
    let digest = RwSignal::new_local(false);
    let quiet = RwSignal::new_local(false);
    // Everything below depends on notifications being on at all.
    let muted = Signal::derive_local(move || !push.get());

    view! {
        Card(class = "notify") {
            CardHeader {
                CardTitle {"Notifications"}
                CardDescription {"Choose what you hear about, and how."}
            }
            CardContent(class = "notify__rows") {
                SettingRow(
                    icon = lucide::BELL,
                    title = "Push notifications",
                    detail = "On this device.",
                    on = push,
                    disabled = Signal::stored_local(false)
                )
                Separator()
                SettingRow(
                    icon = lucide::MAIL,
                    title = "Email",
                    detail = "Replies and mentions as they happen.",
                    on = email,
                    disabled = muted
                )
                SettingRow(
                    icon = lucide::NEWSPAPER,
                    title = "Weekly digest",
                    detail = "One summary every Monday morning.",
                    on = digest,
                    disabled = muted
                )
                SettingRow(
                    icon = lucide::MOON,
                    title = "Quiet hours",
                    detail = "Hold everything between 22:00 and 07:00.",
                    on = quiet,
                    disabled = muted
                )
            }
        }
    }
}

/// An icon, a title and a line of detail, with a switch on the right that the title names.
#[component]
fn SettingRow(
    icon: &'static str,
    title: &'static str,
    detail: &'static str,
    on: RwSignal<bool, zgui::reactive::LocalStorage>,
    disabled: Signal<bool, zgui::reactive::LocalStorage>,
) -> impl IntoView {
    let name = NodeRef::new();
    let control = NodeRef::new();
    view! {
        row(
            class = "notify__row",
            attr:data-disabled = move || disabled.get().then(|| "true".to_owned())
        ) {
            Lucide(icon = icon, class = "notify__icon")
            column(class = "notify__text") {
                Label(node_ref = name, control = control) {{title}}
                text(class = "notify__detail") {{detail}}
            }
            Switch(node_ref = control, checked = on, disabled = disabled, labelled_by = name)
        }
    }
}
