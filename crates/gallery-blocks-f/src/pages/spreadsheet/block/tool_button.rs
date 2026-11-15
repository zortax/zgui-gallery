use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// An icon button with its name in a tooltip. When it does not apply it is disabled rather than
/// hidden, so the toolbar keeps its shape.
#[component]
pub fn ToolButton(
    label: &'static str,
    icon: &'static str,
    #[prop(into, default = Signal::stored_local(false))] disabled: Signal<bool, LocalStorage>,
    on_press: UnsyncCallback<()>,
) -> impl IntoView {
    view! {
        Tooltip {
            TooltipTrigger {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    disabled = disabled,
                    a11y:label = label,
                    on:click = move |_| on_press.run(())
                ) {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
            }
            TooltipContent {{label}}
        }
    }
}

/// A toggle with its name in a tooltip, for a style the active cell has or has not.
#[component]
pub fn ToolToggle(
    label: &'static str,
    icon: &'static str,
    pressed: Binding<bool>,
) -> impl IntoView {
    view! {
        Tooltip {
            TooltipTrigger {
                Toggle(pressed = pressed, size = ToggleSize::Sm, label = label) {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
            }
            TooltipContent {{label}}
        }
    }
}
