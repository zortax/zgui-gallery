use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn SettingsControlled() -> impl IntoView {
    install_stylesheet(
        "example-settings-controlled",
        include_str!("controlled.css"),
    );
    // The page lives here, so it can be restored, deep-linked or set from a command palette.
    let page = RwSignal::new_local("account".to_owned());
    let open =
        move |to: &'static str| move |_: &mut EventCx<'_, events::Click>| page.set(to.to_owned());

    view! {
        column(class = "settings-controlled") {
            row(class = "settings-controlled__bar") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = open("account")
                ) {"Account"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = open("billing")
                ) {"Billing"}
                text(class = "settings-controlled__status") {{move || format!("{:?}", page.get())}}
            }
            Settings(
                page = page,
                label = "Workspace settings",
                class = "settings-controlled__frame"
            ) {
                SettingsPages {
                    SettingsPage(value = "account") {"Account"}
                    SettingsPage(value = "billing") {"Billing"}
                    SettingsPage(value = "members") {"Members"}
                }
                SettingsPane(value = "account") {
                    SettingsGroup {
                        SettingsGroupLabel {"Profile"}
                        SettingsItem(label = "Display name") {
                            Input(
                                default_value = "Ada Lovelace",
                                class = "settings-controlled__input",
                                {..use_settings_item_attrs()}
                            )
                        }
                        SettingsItem(label = "Email") {
                            Input(
                                default_value = "ada@example.com",
                                class = "settings-controlled__input",
                                {..use_settings_item_attrs()}
                            )
                        }
                    }
                }
                SettingsPane(value = "billing") {
                    SettingsGroup {
                        SettingsGroupLabel {"Plan"}
                        SettingsGroupDescription {"Pro, billed yearly. Renews on March 1."}
                        SettingsItem(label = "Change plan") {
                            Button(size = ButtonSize::Sm) {"Upgrade"}
                        }
                    }
                }
                SettingsPane(value = "members") {
                    SettingsGroup {
                        SettingsGroupLabel {"Members"}
                        SettingsItem(
                            label = "Invite links",
                            description = "Anyone with the link can join."
                        ) {
                            Switch({..use_settings_item_attrs()})
                        }
                    }
                }
            }
        }
    }
}
