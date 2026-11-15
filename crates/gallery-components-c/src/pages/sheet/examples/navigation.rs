use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const LINKS: &[(&str, &str)] = &[
    ("Dashboard", lucide::HOUSE),
    ("Inbox", lucide::INBOX),
    ("Calendar", lucide::CALENDAR),
    ("Reports", lucide::CHART_BAR),
    ("Settings", lucide::SETTINGS),
];

#[component]
pub fn SheetNavigation() -> impl IntoView {
    install_stylesheet("example-sheet", include_str!("sheet.css"));
    install_stylesheet("example-sheet-navigation", include_str!("navigation.css"));
    let current = RwSignal::new_local("Inbox");

    view! {
        row(class = "doc-row") {
            Sheet {
                SheetTrigger(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Icon,
                    class = "sheet-nav-trigger",
                    a11y:label = "Open navigation"
                ) {
                    Lucide(icon = lucide::MENU)
                }
                SheetContent(side = SheetSide::Left) {
                    SheetHeader {
                        SheetTitle {"Acme Inc."}
                        SheetDescription {"Enterprise workspace"}
                    }
                    NavLinks(current = current)
                    SheetFooter {
                        row(class = "sheet-nav__user") {
                            Avatar(label = "Olivia Martin") {"OM"}
                            column {
                                text(class = "sheet-nav__name") {"Olivia Martin"}
                                text(class = "sheet-text") {"olivia@acme.dev"}
                            }
                        }
                    }
                }
            }
            text {{move || format!("Current page: {}", current.get())}}
        }
    }
}

/// The links, built each time the sheet opens. Choosing one navigates and closes the sheet.
#[component]
fn NavLinks(current: RwSignal<&'static str, LocalStorage>) -> impl IntoView {
    let links = LINKS
        .iter()
        .map(|(label, icon)| {
            let label = *label;
            view! {
                SheetClose(
                    class = "sheet-nav__link",
                    attr:data-active = move || (current.get() == label).then(|| "true".to_owned()),
                    on:click = move |_| current.set(label)
                ) {
                    Lucide(icon = *icon)
                    text {{label}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! { column(class = "sheet-body sheet-nav", a11y:role = {Role::Navigation}) {{links}} }
}
