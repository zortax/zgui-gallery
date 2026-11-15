use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::client::Client;
use super::transfer::Priority;

/// The context menu of the transfer list.
///
/// One menu serves every row. A secondary press on a row selects it before the menu opens, so
/// the menu acts on the selected transfer. Items that do not apply are disabled rather than
/// left out, so the menu has the same shape for every row. It is anchored to the rows'
/// container, so it stays where it opened while the rows slide under it.
#[component]
pub fn TransferMenu(client: Client, children: Children) -> impl IntoView {
    let toasts = StoredValue::new_local(use_toaster());
    let clipboard = StoredValue::new_local(try_use_clipboard());
    let forced = Binding::controlled(
        Signal::derive_local(move || client.with_selected(|t| t.forced).unwrap_or(false)),
        move |on: bool| client.for_selected(|c, id| c.set_forced(id, on)),
    );
    let priority = Binding::controlled(
        Signal::derive_local(move || {
            client
                .with_selected(|t| t.priority.key().to_owned())
                .unwrap_or_default()
        }),
        move |key: String| {
            client.for_selected(|c, id| c.set_priority(id, Priority::from_key(&key)))
        },
    );
    let http = move || client.with_selected(|t| t.spec.http()).unwrap_or(false);
    let copy = move |_: Client, id: u32| {
        let Some((link, http)) = client.with(id, |t| (t.spec.link(), t.spec.http())) else {
            return;
        };
        clipboard.with_value(|c| {
            if let Some(c) = c {
                c.set_text(ClipboardKind::Standard, link.clone());
            }
        });
        let what = if http {
            "Download URL copied"
        } else {
            "Magnet link copied"
        };
        toasts.with_value(|t| {
            if let Some(t) = t {
                t.push(Toast::new(what).description(link));
            }
        });
    };
    let open_folder = move |_: Client, id: u32| {
        let Some(path) = client.with(id, |t| t.spec.save_path.clone()) else {
            return;
        };
        toasts.with_value(|t| {
            if let Some(t) = t {
                t.push(Toast::new("Opened in Files").description(path));
            }
        });
    };

    view! {
        ContextMenu {
            ContextMenuTrigger(class = "xfer-list__menu-area") {{children.into_view_once()}}
            ContextMenuContent(class = "xfer-menu") {
                MenuItem(disabled = client.unless(Client::can_resume), on_select = on_selected(client, Client::resume)) {
                    Lucide(icon = lucide::PLAY)
                    "Resume"
                }
                MenuItem(disabled = client.unless(Client::can_pause), shortcut = "Space", on_select = on_selected(client, Client::pause)) {
                    Lucide(icon = lucide::PAUSE)
                    "Pause"
                }
                MenuCheckboxItem(checked = forced, disabled = client.unless(Client::can_force)) {"Force start"}
                MenuSeparator()
                MenuItem(disabled = client.unless(|c, id| c.can_shift(id, -1)), on_select = on_selected(client, |c, id| c.shift(id, -1))) {
                    Lucide(icon = lucide::ARROW_UP)
                    "Move up in queue"
                }
                MenuItem(disabled = client.unless(|c, id| c.can_shift(id, 1)), on_select = on_selected(client, |c, id| c.shift(id, 1))) {
                    Lucide(icon = lucide::ARROW_DOWN)
                    "Move down in queue"
                }
                MenuSub {
                    MenuSubTrigger(class = "xfer-menu__sub") {
                        Lucide(icon = lucide::GAUGE)
                        "Priority"
                    }
                    MenuSubContent(class = "xfer-menu") {
                        MenuRadioGroup(value = priority, label = "Priority") {
                            MenuRadioItem(value = "high") {"High"}
                            MenuRadioItem(value = "normal") {"Normal"}
                            MenuRadioItem(value = "low") {"Low"}
                        }
                    }
                }
                MenuSeparator()
                MenuItem(disabled = client.unless(Client::listed), on_select = on_selected(client, open_folder)) {
                    Lucide(icon = lucide::FOLDER_OPEN)
                    "Open folder"
                }
                MenuItem(disabled = client.unless(Client::listed), on_select = on_selected(client, copy)) {
                    Lucide(icon = lucide::LINK)
                    text {{move || if http() { "Copy download URL" } else { "Copy magnet link" }}}
                }
                MenuSeparator()
                MenuItem(
                    disabled = client.unless(Client::listed),
                    destructive = true,
                    shortcut = "Del",
                    on_select = on_selected(client, Client::ask_remove)
                ) {
                    Lucide(icon = lucide::TRASH_2)
                    "Remove…"
                }
            }
        }
    }
}

/// A menu action on the selected transfer.
fn on_selected(client: Client, act: impl Fn(Client, u32) + 'static) -> UnsyncCallback<()> {
    UnsyncCallback::new(move |()| client.for_selected(&act))
}
