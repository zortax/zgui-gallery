use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::annotation::Ink;
use super::reader::Reader;

/// The highlighter's colour: a swatch that opens a menu of inks. Picking one also recolours the
/// selected highlight.
#[component]
pub fn InkMenu(reader: Reader) -> impl IntoView {
    let choice = Binding::controlled(
        Signal::derive_local(move || reader.ink.get().key().to_owned()),
        move |key: String| {
            if let Some(ink) = Ink::ALL.into_iter().find(|i| i.key() == key) {
                reader.set_ink(ink);
            }
        },
    );
    view! {
        DropdownMenu {
            DropdownMenuTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "reader-ink",
                a11y:label = "Highlight colour"
            ) {
                box(class = "reader-ink__swatch", attr:data-ink = move || Some(reader.ink.get().key().to_owned()))
                Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm)
            }
            DropdownMenuContent {
                InkItems(choice = choice)
            }
        }
    }
}

#[component]
fn InkItems(choice: Binding<String>) -> impl IntoView {
    view! {
        MenuRadioGroup(value = choice, label = "Highlight colour") {
            {{Ink::ALL
                .iter()
                .map(|ink| view! {
                    MenuRadioItem(value = ink.key()) {
                        box(class = "reader-ink__swatch", attr:data-ink = {Some(ink.key().to_owned())})
                        {{ink.label()}}
                    }
                }.into_view())
                .collect::<Vec<_>>()}}
        }
    }
}
