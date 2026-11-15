use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// An icon button with a tooltip naming what it does. When it does not apply it stays where
/// it is, disabled.
#[component]
pub fn ToolButton(
    icon: &'static str,
    label: &'static str,
    #[prop(into, default = Signal::stored_local(false))] disabled: Signal<bool, LocalStorage>,
    #[prop(into, optional)] class: Classes,
    #[prop(attrs)] attrs: Attrs,
) -> impl IntoView {
    view! {
        Tooltip {
            TooltipTrigger {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    disabled = disabled,
                    a11y:label = label,
                    class = class,
                    {..attrs}
                ) {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
            }
            TooltipContent {{label}}
        }
    }
}
