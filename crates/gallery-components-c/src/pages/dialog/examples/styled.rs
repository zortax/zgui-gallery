use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const SHORTCUTS: &[(&str, &[&str])] = &[
    ("Search", &["Ctrl", "K"]),
    ("New document", &["Ctrl", "N"]),
    ("Toggle sidebar", &["Ctrl", "B"]),
    ("Duplicate line", &["Ctrl", "Shift", "D"]),
    ("Go to line", &["Ctrl", "G"]),
    ("Close tab", &["Ctrl", "W"]),
    ("Next tab", &["Ctrl", "Tab"]),
    ("Zoom in", &["Ctrl", "+"]),
];

#[component]
pub fn DialogStyled() -> impl IntoView {
    install_stylesheet("example-dialog-styled", include_str!("styled.css"));

    view! {
        Dialog {
            DialogTrigger(variant = ButtonVariant::Secondary, class = "dialog-styled-trigger") {
                Lucide(icon = lucide::KEYBOARD)
                "Keyboard shortcuts"
            }
            DialogContent(class = "dialog-wide") {
                DialogHeader(class = "dialog-wide__header") {
                    DialogTitle {"Keyboard shortcuts"}
                    DialogDescription {"Work faster without leaving the keyboard."}
                }
                ShortcutGrid()
            }
        }
    }
}

#[component]
fn ShortcutGrid() -> impl IntoView {
    let rows = SHORTCUTS
        .iter()
        .map(|(action, keys)| {
            let caps = keys
                .iter()
                .map(|key| view! { Kbd {{*key}} }.into_view())
                .collect::<Vec<_>>();
            view! {
                row(class = "dialog-wide__row") {
                    text {{*action}}
                    spacer()
                    KbdGroup {{caps}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! { box(class = "dialog-wide__grid") {{rows}} }
}
