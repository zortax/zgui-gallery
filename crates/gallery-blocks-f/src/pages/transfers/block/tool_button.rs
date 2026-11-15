use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// An icon button of the header's toolbar, named by its tooltip. It is always there; when it
/// does not apply to the selection it is disabled in place.
#[component]
pub fn ToolButton(
    icon: &'static str,
    label: &'static str,
    disabled: Signal<bool, LocalStorage>,
    /// The key that does the same, shown in the tooltip.
    #[prop(optional)]
    keys: Option<&'static str>,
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
                    class = class,
                    a11y:label = label,
                    {..attrs}
                ) {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
            }
            TooltipContent {
                row(class = "xfer-tip") {
                    text {{label}}
                    {keys.map(|k| view! { Kbd {{k}} }.into_view())}
                }
            }
        }
    }
}
