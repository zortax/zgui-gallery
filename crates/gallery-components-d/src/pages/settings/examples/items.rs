use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn SettingsItems() -> impl IntoView {
    install_stylesheet("example-settings-items", include_str!("items.css"));

    view! {
        Settings(default_page = "editor", label = "Editor settings", class = "settings-items") {
            SettingsPages {
                SettingsPage(value = "editor") {"Editor"}
            }
            SettingsPane(value = "editor") { EditorPane() }
        }
    }
}

#[component]
fn EditorPane() -> impl IntoView {
    let wrap = RwSignal::new_local(true);
    let ruler = RwSignal::new_local(100.0);
    // Binding the control's element lets a press on the label move focus to it.
    let font = NodeRef::new();

    view! {
        SettingsGroup {
            SettingsGroupLabel {"Text"}
            SettingsGroupDescription {"Every kind of control fits the trailing edge of an item."}
            SettingsItem(label = "Font family", control = font) {
                Input(
                    node_ref = font,
                    default_value = "JetBrains Mono",
                    class = "settings-items__field",
                    {..use_settings_item_attrs()}
                )
            }
            SettingsItem(label = "Word wrap", description = "Wrap long lines at the ruler.") {
                Switch(checked = wrap, {..use_settings_item_attrs()})
            }
            // Fades the row and stops it answering while word wrap is off.
            SettingsItem(
                label = "Wrap column",
                description = "Only used while word wrap is on.",
                disabled = Signal::derive_local(move || !wrap.get())
            ) {
                text {{move || format!("{}", ruler.get())}}
                Slider(
                    value = ruler,
                    min = 60.0,
                    max = 140.0,
                    step = 10.0,
                    disabled = Signal::derive_local(move || !wrap.get()),
                    class = "settings-items__field",
                    {..use_settings_item_attrs()}
                )
            }
            SettingsItem(label = "Tab size") {
                ToggleGroup(
                    default_value = vec!["4".to_owned()],
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    {..use_settings_item_attrs()}
                ) {
                    ToggleGroupItem(value = "2") {"2"}
                    ToggleGroupItem(value = "4") {"4"}
                    ToggleGroupItem(value = "8") {"8"}
                }
            }
            SettingsItem(label = "Keybindings", description = "Edit the keymap as JSON.") {
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Open keymap"}
            }
        }
    }
}
