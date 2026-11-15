use std::time::Duration;

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::request::Request;
use super::url_editor::UrlEditorProps;
use super::var_card::VarCardProps;
use super::workspace::Workspace;

/// The variable under the pointer: the bytes of the URL it covers, and its name.
pub type Hovered = RwSignal<Option<(std::ops::Range<usize>, String)>, LocalStorage>;

/// The URL, with its variables coloured and chipped, and a hover card that says what the
/// variable under the pointer stands for in each environment.
///
/// The card is a `HoverCard` whose trigger is not an element of its own but a box laid over
/// the variable the pointer rests on: the field hit-tests the pointer against the text and
/// tells the card's hover intent when a variable is entered and left, so the card keeps the
/// usual delays and stays open while the pointer travels onto it.
#[component]
pub fn UrlField(ws: Workspace, request: Request) -> impl IntoView {
    let hovered: Hovered = RwSignal::new_local(None);
    // The colours depend on the environment: a variable it leaves unset is marked as missing.
    let env = ws.env;
    let repaint = RenderEffect::new(move |_| {
        let def = env.def();
        if let Some(editor) = request.url_editor.get_value() {
            super::url_paint::paint_url(&editor, def);
        }
    });
    on_cleanup_local(move || drop(repaint));

    view! {
        HoverCard(delay = Duration::from_millis(350), close_delay = Duration::from_millis(250)) {
            UrlEditor(ws = ws, request = request, hovered = hovered)
            HoverCardContent(class = "apic-varcard", placement = Placement::new(Side::Bottom, Align::Start), offset = 6.0) {
                VarCard(ws = ws, hovered = hovered)
            }
        }
    }
}
