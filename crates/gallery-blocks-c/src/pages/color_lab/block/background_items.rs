use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::color::Rgb;
use super::lab::Lab;
use super::paint::Paint;

/// The menu's items. Menu content is rebuilt each time it opens, so the library is read here,
/// when the menu is built, rather than captured when the trigger was.
#[component]
pub fn BackgroundItems(lab: Lab) -> impl IntoView {
    let item = move |name: String, paint: Paint| {
        let paint = Paint {
            alpha: 1.0,
            ..paint
        };
        let choose = UnsyncCallback::new(move |()| lab.background.set(paint));
        view! {
            MenuItem(on_select = choose) {
                box(class = "lab-menu-chip", style:background-color = Some(paint.css()))
                text(class = "lab-menu-name") {{name}}
                text(class = "lab-menu-value") {{paint.to_hex()}}
            }
        }
        .into_view()
    };
    let swatches = lab.library.with_untracked(|library| {
        library
            .iter()
            .filter(|s| s.paint.alpha >= 1.0)
            .map(|s| item(s.name.clone(), s.paint))
            .collect::<Vec<_>>()
    });

    view! {
        MenuLabel {"Measure against"}
        {item("White".to_owned(), Paint::new(Rgb::WHITE, 1.0))}
        {item("Black".to_owned(), Paint::new(Rgb::BLACK, 1.0))}
        MenuSeparator()
        MenuLabel {"Library"}
        ScrollArea(class = "lab-backgrounds__scroll", label = "Library swatches") {
            column {{swatches}}
        }
    }
}
