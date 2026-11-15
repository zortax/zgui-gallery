use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::choice_row::ChoiceRowProps;
use super::data::{INPUTS, OUTPUTS, Port};
use super::shell::{Page, Shell};
use super::sub_page::SubPageProps;

/// The sound page: where sound goes, and where it comes from. A Bluetooth port stays listed
/// while its device is away, disabled and saying so, so the list never changes length.
#[component]
pub fn SoundPage(shell: Shell) -> impl IntoView {
    let output = Binding::controlled(
        Signal::derive_local(move || shell.output_in_use().to_string()),
        move |key: String| shell.output.set(key.parse().unwrap_or(0)),
    );
    let input = Binding::controlled(
        Signal::derive_local(move || shell.input_in_use().to_string()),
        move |key: String| shell.input.set(key.parse().unwrap_or(0)),
    );
    let rows = move |ports: &'static [Port], choose: fn(Shell, usize)| {
        ports
            .iter()
            .enumerate()
            .map(move |(n, port)| {
                let away = move || !shell.port_ready(port.device);
                view! {
                    ChoiceRow(
                        value = KEYS[n],
                        icon = port.icon,
                        name = port.name,
                        detail = Signal::derive_local(move || {
                            if away() { "Not connected".to_owned() } else { port.detail.to_owned() }
                        }),
                        disabled = Signal::derive_local(away),
                        on_choose = UnsyncCallback::new(move |()| choose(shell, n))
                    )
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    };

    view! {
        SubPage(shell = shell, page = Page::Sound, title = "Sound", footer = "Sound Settings") {
            column(class = "qs-pane") {
                text(class = "qs-pane__heading") {"Output"}
                RadioGroup(value = output, label = "Sound output", class = "qs-choices") {
                    {rows(OUTPUTS, |shell, n| shell.output.set(n))}
                }
                text(class = "qs-pane__heading") {"Input"}
                RadioGroup(value = input, label = "Sound input", class = "qs-choices") {
                    {rows(INPUTS, |shell, n| shell.input.set(n))}
                }
            }
        }
    }
}

/// The ports' values in their radio groups.
const KEYS: [&str; 3] = ["0", "1", "2"];
