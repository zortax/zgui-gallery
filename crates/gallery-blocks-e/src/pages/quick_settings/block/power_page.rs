use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::battery_card::BatteryCardProps;
use super::choice_row::ChoiceRowProps;
use super::data::PowerMode;
use super::shell::{Page, Shell};
use super::sub_page::SubPageProps;

/// The power page: the three power modes, and the battery, whose time left follows the mode.
#[component]
pub fn PowerPage(shell: Shell) -> impl IntoView {
    let mode = Binding::controlled(
        Signal::derive_local(move || shell.power.get().key().to_owned()),
        move |key: String| shell.power.set(PowerMode::from_key(&key)),
    );
    let rows = PowerMode::ALL
        .into_iter()
        .map(|power| {
            view! {
                ChoiceRow(
                    value = power.key(),
                    icon = power.icon(),
                    name = power.name(),
                    detail = Signal::derive_local(move || power.detail().to_owned()),
                    on_choose = UnsyncCallback::new(move |()| shell.power.set(power))
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        SubPage(shell = shell, page = Page::Power, title = "Power Mode", footer = "Power Settings") {
            column(class = "qs-pane") {
                text(class = "qs-pane__heading") {"Power Mode"}
                RadioGroup(value = mode, label = "Power mode", class = "qs-choices") {
                    {rows}
                }
                text(class = "qs-pane__heading") {"Battery"}
                BatteryCard(shell = shell)
            }
        }
    }
}
