use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// A toolbar button with a tooltip. When it does not apply it stays where it is, disabled, and
/// its tooltip says why instead of what it does.
#[component]
pub fn ToolButton(
    icon: &'static str,
    label: &'static str,
    /// What it does, for the tooltip.
    hint: &'static str,
    /// Why it cannot be used now, or `None` when it can.
    reason: Signal<Option<String>, LocalStorage>,
    #[prop(into, optional)] class: Classes,
    #[prop(attrs)] attrs: Attrs,
) -> impl IntoView {
    let disabled = Signal::derive_local(move || reason.with(Option::is_some));
    let why = move || reason.get().unwrap_or_else(|| hint.to_owned());

    view! {
        Tooltip {
            TooltipTrigger {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    disabled = disabled,
                    class = class,
                    {..attrs}
                ) {
                    Lucide(icon = icon, size = IconSize::Sm)
                    text {{label}}
                }
            }
            TooltipContent(class = "dpart-tip") {
                column(class = "dpart-tip__body") {
                    text(class = "dpart-tip__title") {{label}}
                    box(class = "dpart-tip__text") {{move || why()}}
                }
            }
        }
    }
}
