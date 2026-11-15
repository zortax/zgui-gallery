use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// A toolbar button with a tooltip that names it and its key. While it cannot act it is
/// disabled, never hidden, so the buttons after it keep their places.
#[component]
pub fn ToolButton(
    tip: &'static str,
    #[prop(optional)] keys: Option<&'static str>,
    class: &'static str,
    #[prop(default = ButtonVariant::Ghost)] variant: ButtonVariant,
    #[prop(default = ButtonSize::Sm)] size: ButtonSize,
    #[prop(into, default = Signal::stored_local(false))] disabled: Signal<bool, LocalStorage>,
    on_press: UnsyncCallback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        Tooltip {
            TooltipTrigger {
                Button(
                    variant = variant,
                    size = size,
                    class = class,
                    disabled = disabled,
                    a11y:label = tip,
                    on:click = move |_| on_press.run(())
                ) {
                    {children.into_view_once()}
                }
            }
            TooltipContent {
                row(class = "sqlw-tip") {
                    text {{tip}}
                    {keys.map(|keys| view! { Kbd {{keys}} }.into_view())}
                }
            }
        }
    }
}
