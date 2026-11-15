use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::client::Client;
use super::data::State;
use super::speed_limits::SpeedLimitsProps;
use super::tool_button::ToolButtonProps;

/// The window's title, the toolbar that acts on the selected transfer, the search, the speed
/// limits and Add. Every button stays where it is; what does not apply is disabled.
#[component]
pub fn HeaderBar(client: Client) -> impl IntoView {
    let query = Binding::controlled(
        Signal::derive_local(move || client.query.get()),
        move |text: String| client.search(text),
    );
    let summary = move || {
        client.swarm.with(|s| {
            let count = |state: State| s.listed().filter(|t| t.state == state).count();
            format!(
                "{} transfers · {} downloading · {} seeding",
                s.listed().count(),
                count(State::Downloading),
                count(State::Seeding)
            )
        })
    };
    let on_selected = move |act: fn(Client, u32)| {
        move |_: &mut EventCx<'_, events::Click>| client.for_selected(act)
    };

    view! {
        row(class = "xfer-head") {
            box(class = "xfer-head__logo") {
                Lucide(icon = lucide::ARROW_DOWN_UP, size = IconSize::Md)
            }
            column(class = "xfer-head__titles") {
                text(class = "xfer-head__name") {"Transfers"}
                text(class = "xfer-head__summary") {{summary}}
            }
            row(class = "xfer-tools", a11y:role = {Role::Toolbar}, a11y:label = "Selected transfer") {
                ToolButton(
                    icon = lucide::PLAY,
                    label = "Resume",
                    disabled = client.unless(Client::can_resume),
                    class = "xfer-tools__resume",
                    on:click = on_selected(Client::resume)
                )
                ToolButton(
                    icon = lucide::PAUSE,
                    label = "Pause",
                    keys = "Space",
                    disabled = client.unless(Client::can_pause),
                    class = "xfer-tools__pause",
                    on:click = on_selected(Client::pause)
                )
                Separator(orientation = SeparatorOrientation::Vertical, class = "xfer-tools__sep")
                ToolButton(
                    icon = lucide::ARROW_UP,
                    label = "Move up in queue",
                    disabled = client.unless(|c, id| c.can_shift(id, -1)),
                    class = "xfer-tools__up",
                    on:click = on_selected(|c, id| c.shift(id, -1))
                )
                ToolButton(
                    icon = lucide::ARROW_DOWN,
                    label = "Move down in queue",
                    disabled = client.unless(|c, id| c.can_shift(id, 1)),
                    class = "xfer-tools__down",
                    on:click = on_selected(|c, id| c.shift(id, 1))
                )
                Separator(orientation = SeparatorOrientation::Vertical, class = "xfer-tools__sep")
                ToolButton(
                    icon = lucide::TRASH_2,
                    label = "Remove…",
                    keys = "Del",
                    disabled = client.unless(Client::listed),
                    class = "xfer-tools__remove",
                    on:click = on_selected(Client::ask_remove)
                )
            }
            InputGroup(class = "xfer-head__search") {
                InputGroupAddon { Lucide(icon = lucide::SEARCH) }
                InputGroupInput(value = query, placeholder = "Filter by name", a11y:label = "Filter transfers")
            }
            SpeedLimits(client = client)
            Button(size = ButtonSize::Sm, class = "xfer-head__add", on:click = move |_| client.adding.begin()) {
                Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                "Add"
            }
        }
    }
}
