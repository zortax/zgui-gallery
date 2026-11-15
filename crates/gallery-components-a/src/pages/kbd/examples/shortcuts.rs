use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("shortcuts.css");

/// Mac and PC spellings of each shortcut; a key per entry.
const SHORTCUTS: &[(&str, &[&str], &[&str])] = &[
    ("Command palette", &["⌘", "K"], &["Ctrl", "K"]),
    ("Toggle sidebar", &["⌘", "B"], &["Ctrl", "B"]),
    ("Find in file", &["⌘", "F"], &["Ctrl", "F"]),
    ("Go to line", &["⌃", "G"], &["Ctrl", "G"]),
    ("Format document", &["⇧", "⌥", "F"], &["Shift", "Alt", "F"]),
    ("Close tab", &["⌘", "W"], &["Ctrl", "W"]),
];

#[component]
pub fn KbdShortcuts() -> impl IntoView {
    install_stylesheet("example-kbd-shortcuts", CSS);
    let platform = RwSignal::new_local(vec!["pc".to_owned()]);
    let mac = Signal::derive_local(move || platform.with(|on| on.iter().any(|p| p == "mac")));

    view! {
        column(class = "kbd-sheet") {
            row(class = "kbd-sheet__header") {
                text(class = "kbd-sheet__title") {"Keyboard shortcuts"}
                ToggleGroup(
                    // Controlled, so pressing the active item cannot leave no platform chosen.
                    value = Binding::controlled(platform, move |next: Vec<String>| {
                        if !next.is_empty() {
                            platform.set(next);
                        }
                    }),
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Platform"
                ) {
                    ToggleGroupItem(value = "mac") {"macOS"}
                    ToggleGroupItem(value = "pc") {"Windows · Linux"}
                }
            }
            column(class = "kbd-sheet__list") {
                {SHORTCUTS
                    .iter()
                    .map(|(action, mac_keys, pc_keys)| {
                        let keys = move || if mac.get() { *mac_keys } else { *pc_keys };
                        view! {
                            row(class = "kbd-sheet__row") {
                                text {{*action}}
                                KbdGroup {
                                    for cap in move || keys().to_vec(), key = |cap: &&str| *cap {
                                        Kbd {{cap}}
                                    }
                                }
                            }
                        }
                        .into_view()
                    })
                    .collect::<Vec<_>>()}
            }
        }
    }
}
