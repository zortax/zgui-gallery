use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::json::{Line, Tok, lines};
use super::panel_bar::PanelBarProps;
use super::workspace::Workspace;

/// The layout signal, printed. It is read-only: the layout changes by docking, and this shows
/// what that did, line by line, as it happens.
#[component]
pub fn LayoutView(ws: Workspace) -> impl IntoView {
    let dock = ws.dock;
    let clipboard = try_use_clipboard();
    let (layout, preset) = (dock.layout, dock.preset);
    let doc = Memo::new(move |_| {
        let modified = dock.modified();
        layout.with(|l| lines(l, preset.get(), modified))
    });
    let numbered = move || doc.with(|d| d.iter().cloned().enumerate().collect::<Vec<_>>());
    let copy = move |_: &mut EventCx<'_, events::Click>| {
        if let Some(clipboard) = &clipboard {
            let text = doc.with_untracked(|d| d.iter().map(plain).collect::<Vec<_>>().join("\n"));
            clipboard.set_text(ClipboardKind::Standard, text);
        }
    };

    view! {
        column(class = "dockw-pane") {
            PanelBar(title = "layout.json") {
                Badge(variant = BadgeVariant::Outline, class = "dockw-readonly") {"read-only"}
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::IconXs, a11y:label = "Copy the layout", on:click = copy) {
                    Lucide(icon = lucide::COPY)
                }
            }
            box(class = "dockw-json", a11y:role = {Role::Document}, a11y:label = "Layout as JSON") {
                for entry in move || numbered(), key = |(n, l): &(usize, Line)| (*n, plain(l)) {
                    JsonLine(number = entry.0 + 1, line = entry.1)
                }
            }
        }
    }
}

/// One line: its number, and its pieces coloured by what they are.
#[component]
fn JsonLine(number: usize, line: Line) -> impl IntoView {
    let parts = line
        .parts
        .iter()
        .map(|(tok, text)| {
            view! { text(class = "dockw-json__tok", attr:data-tok = kind(*tok)) {{text.clone()}} }
                .into_view()
        })
        .collect::<Vec<_>>();
    view! {
        row(class = "dockw-json__line") {
            text(class = "dockw-json__no") {{number.to_string()}}
            row(class = "dockw-json__code", style:padding-left = format!("{}ch", line.depth * 2)) {{parts}}
        }
    }
}

fn plain(line: &Line) -> String {
    let mut out = " ".repeat(line.depth * 2);
    for (_, text) in &line.parts {
        out.push_str(text);
    }
    out
}

fn kind(tok: Tok) -> &'static str {
    match tok {
        Tok::Punct => "punct",
        Tok::Key => "key",
        Tok::Str => "str",
        Tok::Num => "num",
        Tok::Lit => "lit",
    }
}
