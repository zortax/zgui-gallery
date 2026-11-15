use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::crumbs::CrumbsProps;
use super::tool_button::ToolButtonProps;
use super::usage::Usage;
use super::view_switch::ViewSwitchProps;

/// Back and Up, the path of the folder shown, and the choice of view.
#[component]
pub fn Toolbar(usage: Usage) -> impl IntoView {
    let no_back = Signal::derive_local(move || usage.history.with(Vec::is_empty));
    let at_top = Signal::derive_local(move || usage.folder.get() == 0);

    view! {
        row(class = "dusage-toolbar") {
            row(class = "dusage-toolbar__nav") {
                ToolButton(
                    icon = lucide::ARROW_LEFT,
                    label = "Back",
                    disabled = no_back,
                    class = "dusage-toolbar__back",
                    on:click = move |_| usage.back()
                )
                ToolButton(
                    icon = lucide::ARROW_UP,
                    label = "Enclosing folder",
                    disabled = at_top,
                    class = "dusage-toolbar__up",
                    on:click = move |_| usage.up()
                )
            }
            Crumbs(usage = usage)
            ViewSwitch(usage = usage)
        }
    }
}
