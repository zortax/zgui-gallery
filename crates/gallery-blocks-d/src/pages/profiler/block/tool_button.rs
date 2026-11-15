use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// An icon button with a tooltip that names it and its key. It is disabled, never hidden, while
/// it cannot act.
#[component]
pub fn ToolButton(
    tip: &'static str,
    keys: &'static str,
    class: &'static str,
    disabled: Signal<bool, LocalStorage>,
    on_press: UnsyncCallback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        Tooltip {
            TooltipTrigger {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::IconSm,
                    class = class,
                    disabled = disabled,
                    a11y:label = tip,
                    on:click = move |_| on_press.run(())
                ) {
                    {children.into_view_once()}
                }
            }
            TooltipContent {
                row(class = "prof-tip") {
                    text {{tip}}
                    Kbd {{keys}}
                }
            }
        }
    }
}
