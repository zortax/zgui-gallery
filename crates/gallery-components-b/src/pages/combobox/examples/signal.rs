use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

const STATIONS: [(&str, &str); 8] = [
    ("kgx", "London King's Cross"),
    ("edb", "Edinburgh Waverley"),
    ("man", "Manchester Piccadilly"),
    ("bhm", "Birmingham New Street"),
    ("lds", "Leeds"),
    ("yrk", "York"),
    ("bri", "Bristol Temple Meads"),
    ("gla", "Glasgow Central"),
];

#[component]
pub fn ComboboxSignal() -> impl IntoView {
    install_stylesheet("example-combobox-state", CSS);
    // Shared both ways: the combobox writes it, and the recent-trip buttons write it too.
    let from = RwSignal::new_local(String::new());
    let name_of = move |code: String| {
        STATIONS
            .iter()
            .find(|(c, _)| *c == code)
            .map_or("—", |(_, name)| *name)
    };

    view! {
        column(class = "doc-stack") {
            Combobox(value = from) {
                ComboboxInput(placeholder = "Departing from…", label = "Departure station")
                ComboboxContent {
                    {STATIONS
                        .iter()
                        .map(|(code, name)| {
                            view! { ComboboxItem(value = *code, text = *name) {{*name}} }
                                .into_view()
                        })
                        .collect::<Vec<_>>()}
                    ComboboxEmpty {"No station by that name."}
                }
            }
            row(class = "combobox-state") {
                text {"Recent"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| from.set("yrk".to_owned())
                ) {"York"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| from.set("edb".to_owned())
                ) {"Edinburgh"}
            }
            row(class = "combobox-state") {
                text {"Departing from"}
                text(class = "combobox-state__value") {{move || name_of(from.get())}}
            }
        }
    }
}
