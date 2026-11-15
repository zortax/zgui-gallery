use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// An icon button named in a tooltip, with its shortcut when it has one. When it does not apply
/// it is disabled rather than hidden, so the bar keeps its shape.
#[component]
pub fn ToolButton(
    icon: &'static str,
    label: &'static str,
    #[prop(optional)] keys: Option<&'static str>,
    #[prop(into, default = Signal::stored_local(false))] disabled: Signal<bool, LocalStorage>,
    on_press: UnsyncCallback<()>,
) -> impl IntoView {
    let tip = tip_text(label, keys);
    view! {
        Tooltip {
            TooltipTrigger {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    disabled = disabled,
                    class = "reader-tool",
                    a11y:label = label,
                    on:click = move |_| on_press.run(())
                ) {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
            }
            TooltipContent {{tip.clone()}}
        }
    }
}

/// A toggle with its name in a tooltip, for something that is on or off.
#[component]
pub fn ToolToggle(
    icon: &'static str,
    label: &'static str,
    #[prop(optional)] keys: Option<&'static str>,
    pressed: Binding<bool>,
) -> impl IntoView {
    let tip = tip_text(label, keys);
    view! {
        Tooltip {
            TooltipTrigger {
                Toggle(pressed = pressed, size = ToggleSize::Sm, label = label, class = "reader-tool") {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
            }
            TooltipContent {{tip.clone()}}
        }
    }
}

/// A tooltip's text: the name, and the shortcut after it.
fn tip_text(label: &str, keys: Option<&str>) -> String {
    match keys {
        Some(keys) => format!("{label}   {keys}"),
        None => label.to_owned(),
    }
}
