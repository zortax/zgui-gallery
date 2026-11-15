use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Accessory as Kind;

/// What sits at the end of a result row: its shortcut in keycaps, or what kind of thing it is.
#[component]
pub fn Accessory(accessory: Kind) -> impl IntoView {
    match accessory {
        Kind::Keys(keys) => AnyView::new(view! {
            KbdGroup(class = "launcher-acc") {
                for key in move || keys.to_vec(), key = |k: &&str| *k {
                    Kbd {{key}}
                }
            }
        }),
        Kind::Label(label) => AnyView::new(view! { text(class = "launcher-acc") {{label}} }),
    }
}
