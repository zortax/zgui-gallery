use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::reader::Reader;
use super::tool_button::ToolButtonProps;

/// The page buttons and the page field: "3 / 12". The field shows the page being read and
/// follows the scrolling; while it is being typed in it shows what is typed, and Enter goes
/// there. Its width is fixed and the total is a tabular number, so the buttons never move.
#[component]
pub fn PageNav(reader: Reader) -> impl IntoView {
    let pages = reader.page_count();
    let draft = RwSignal::new_local(None::<String>);
    let value = Binding::controlled(
        Signal::derive_local(move || {
            draft
                .get()
                .unwrap_or_else(|| (reader.page.get() + 1).to_string())
        }),
        move |text: String| draft.set(Some(text)),
    );
    let field = NodeRef::new();
    let go = move || {
        if let Some(n) = draft
            .get_untracked()
            .and_then(|t| t.trim().parse::<usize>().ok())
        {
            reader.go_to_page(n.clamp(1, pages) - 1);
        }
        draft.set(None);
    };
    let first = Signal::derive_local(move || reader.page.get() == 0);
    let last = Signal::derive_local(move || reader.page.get() + 1 == pages);

    view! {
        row(class = "reader-pagenav") {
            ToolButton(
                icon = lucide::CHEVRON_LEFT,
                label = "Previous page",
                keys = "Alt+Left",
                disabled = first,
                on_press = UnsyncCallback::new(move |()| reader.step_page(-1))
            )
            Input(
                node_ref = field,
                value = value,
                label = "Page",
                class = "reader-pagenav__field",
                on:focus_in = move |_| field.select_all(),
                on:focus_out = move |_| draft.set(None),
                on:key_down = move |ev| match &ev.key {
                    Key::Named(NamedKey::Enter) => {
                        go();
                        reader.port.focus();
                        ev.prevent_default();
                    }
                    Key::Named(NamedKey::Escape) => {
                        draft.set(None);
                        reader.port.focus();
                        ev.prevent_default();
                        ev.stop_propagation();
                    }
                    _ => {}
                }
            )
            text(class = "reader-pagenav__total") {{format!("/ {pages}")}}
            ToolButton(
                icon = lucide::CHEVRON_RIGHT,
                label = "Next page",
                keys = "Alt+Right",
                disabled = last,
                on_press = UnsyncCallback::new(move |()| reader.step_page(1))
            )
        }
    }
}
