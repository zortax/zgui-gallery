use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::shell::Shell;
use super::wifi::Link;

/// The password, inside a network's row. The row opens by transitioning its grid row from
/// `0fr` to `1fr`, so the rows under it slide down as it grows, and closes the same way.
///
/// What was wrong with the password has its own line from the start, so an error fades in
/// without moving the buttons.
#[component]
pub fn PasswordDrawer(
    shell: Shell,
    index: usize,
    /// The network's row, which gets the focus back when the drawer closes around it.
    row: NodeRef,
) -> impl IntoView {
    let wifi = shell.wifi;
    let open = move || wifi.link(index) == Link::Asking;
    let drawer = NodeRef::new();
    let field = NodeRef::new();
    let focused = focused_node();
    let password = Binding::controlled(
        Signal::derive_local(move || {
            if open() {
                wifi.password.get()
            } else {
                String::new()
            }
        }),
        move |text: String| wifi.type_password(text),
    );
    let wrong = Signal::derive_local(move || open() && wifi.error.with(Option::is_some));
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| match ev.key {
        Key::Named(NamedKey::Enter) => {
            wifi.submit();
            ev.prevent_default();
        }
        // Escape closes the row before it reaches the flyout, which would close the page.
        Key::Named(NamedKey::Escape) => {
            wifi.cancel();
            ev.prevent_default();
            ev.stop_propagation();
        }
        _ => {}
    };
    // Opening the row puts the caret in the field. Closing it, by Escape, Connect or a join,
    // hands the focus back to the network's row if it was inside, so it does not vanish with
    // the field.
    let follow = RenderEffect::new(move |was_open: Option<bool>| {
        let open = open();
        if open {
            field.focus();
        } else if was_open == Some(true)
            && focused
                .get_untracked()
                .is_some_and(|node| drawer.contains(node))
        {
            row.focus();
        }
        open
    });
    on_cleanup_local(move || drop(follow));

    view! {
        box(class = "qs-drawer", node_ref = drawer, attr:data-open = move || Some(open().to_string())) {
            // The inner box clips; the padding is one level further in, so a closed row is
            // truly zero high.
            box(class = "qs-drawer__inner") {
                column(class = "qs-drawer__pad", on:key_down = on_key) {
                    row(class = "qs-drawer__form") {
                        Input(
                            value = password,
                            secure = true,
                            invalid = wrong,
                            node_ref = field,
                            placeholder = "Password",
                            label = "Network password",
                            class = "qs-drawer__field"
                        )
                        Button(size = ButtonSize::Sm, class = "qs-drawer__connect", on:click = move |_| wifi.submit()) {
                            "Connect"
                        }
                    }
                    text(
                        class = "qs-drawer__error",
                        attr:data-shown = move || Some(wrong.get().to_string()),
                        a11y:live = zgui::vocab::Live::Assertive
                    ) {{move || wifi.error.get().unwrap_or_default()}}
                }
            }
        }
    }
}
