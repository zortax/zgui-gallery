use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// An icon button named in a tooltip, with its shortcut when it has one. It is disabled rather
/// than removed when there is nothing for it to do, so the buttons beside it never move.
#[component]
pub fn ToolButton<F: Fn() + 'static>(
    icon: &'static str,
    #[prop(into)] label: String,
    #[prop(optional)] keys: Option<&'static str>,
    #[prop(into, default = Signal::stored_local(false))] disabled: Signal<bool, LocalStorage>,
    on_press: F,
) -> impl IntoView {
    let tip = match keys {
        Some(keys) => format!("{label}  {keys}"),
        None => label.clone(),
    };
    view! {
        Tooltip {
            TooltipTrigger {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    disabled = disabled,
                    class = "kb-tool",
                    a11y:label = label,
                    on:click = move |_| on_press()
                ) {
                    Lucide(icon = icon, size = IconSize::Sm)
                }
            }
            TooltipContent {{tip.clone()}}
        }
    }
}
