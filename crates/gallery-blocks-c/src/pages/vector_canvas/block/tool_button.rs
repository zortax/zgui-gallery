use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// An icon button with a tooltip naming what it does and its shortcut. It stays in place when
/// it does not apply, and is disabled instead.
#[component]
pub fn ToolButton(
    icon: &'static str,
    label: &'static str,
    #[prop(optional)] keys: Option<&'static str>,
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
            TooltipContent(class = "vc-tip") {
                text {{label}}
                {keys.map(|keys| view! { Kbd {{keys}} }.into_view())}
            }
        }
    }
}
