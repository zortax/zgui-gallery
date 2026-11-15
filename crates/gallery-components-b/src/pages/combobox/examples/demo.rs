use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

const COUNTRIES: [(&str, &str); 48] = [
    ("ar", "Argentina"),
    ("au", "Australia"),
    ("at", "Austria"),
    ("be", "Belgium"),
    ("br", "Brazil"),
    ("ca", "Canada"),
    ("cl", "Chile"),
    ("cn", "China"),
    ("co", "Colombia"),
    ("hr", "Croatia"),
    ("cz", "Czechia"),
    ("dk", "Denmark"),
    ("eg", "Egypt"),
    ("ee", "Estonia"),
    ("fi", "Finland"),
    ("fr", "France"),
    ("de", "Germany"),
    ("gr", "Greece"),
    ("hu", "Hungary"),
    ("is", "Iceland"),
    ("in", "India"),
    ("id", "Indonesia"),
    ("ie", "Ireland"),
    ("il", "Israel"),
    ("it", "Italy"),
    ("jp", "Japan"),
    ("ke", "Kenya"),
    ("lv", "Latvia"),
    ("lt", "Lithuania"),
    ("mx", "Mexico"),
    ("ma", "Morocco"),
    ("nl", "Netherlands"),
    ("nz", "New Zealand"),
    ("ng", "Nigeria"),
    ("no", "Norway"),
    ("pe", "Peru"),
    ("pl", "Poland"),
    ("pt", "Portugal"),
    ("ro", "Romania"),
    ("sg", "Singapore"),
    ("za", "South Africa"),
    ("kr", "South Korea"),
    ("es", "Spain"),
    ("se", "Sweden"),
    ("ch", "Switzerland"),
    ("ua", "Ukraine"),
    ("gb", "United Kingdom"),
    ("us", "United States"),
];

#[component]
pub fn ComboboxDemo() -> impl IntoView {
    install_stylesheet("example-combobox-demo", CSS);
    let name = NodeRef::new();
    let country = RwSignal::new_local(String::new());
    let chosen_name = move || {
        let code = country.get();
        COUNTRIES
            .iter()
            .find(|(c, _)| *c == code)
            .map(|(_, name)| *name)
    };

    view! {
        column(class = "combobox-demo") {
            Label(node_ref = name) {"Ship to"}
            Combobox(value = country) {
                ComboboxInput(
                    placeholder = "Search 48 countries…",
                    labelled_by = name,
                    class = "shot-combobox-demo" // gallery:hide
                )
                ComboboxContent(class = "combobox-demo__list") {
                    {COUNTRIES
                        .iter()
                        .map(|(code, name)| {
                            // `text` is what the option is searched by and announced as.
                            view! { ComboboxItem(value = *code, text = *name) {{*name}} }
                                .into_view()
                        })
                        .collect::<Vec<_>>()}
                    ComboboxEmpty {"We don't ship there yet."}
                }
            }
            row(class = "combobox-demo__chosen") {
                Lucide(icon = lucide::TRUCK, size = IconSize::Sm)
                text {{move || match chosen_name() {
                    Some(name) => format!("Delivering to {name} in 3–5 working days."),
                    None => "Choose a country to see delivery times.".to_owned(),
                }}}
            }
        }
    }
}
