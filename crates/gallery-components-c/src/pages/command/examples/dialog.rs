use std::cell::RefCell;
use std::rc::Rc;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Value, label, icon, shortcut.
type Entry = (&'static str, &'static str, &'static str, &'static str);

const NAVIGATION: &[Entry] = &[
    ("go-inbox", "Go to inbox", lucide::INBOX, "G I"),
    ("go-calendar", "Go to calendar", lucide::CALENDAR, "G C"),
    ("go-settings", "Go to settings", lucide::SETTINGS, "G S"),
];

const ACTIONS: &[Entry] = &[
    ("new-doc", "New document", lucide::FILE_PLUS, "Ctrl N"),
    ("invite", "Invite people", lucide::USER_PLUS, ""),
    ("sign-out", "Sign out", lucide::LOG_OUT, ""),
];

#[component]
pub fn CommandDialogDemo() -> impl IntoView {
    let open = RwSignal::new_local(false);
    let ran = RwSignal::new_local(None::<&'static str>);

    view! {
        column(class = "doc-stack") {
            Button(
                variant = ButtonVariant::Outline,
                class = "command-dialog-open",
                on:click = move |_| open.set(true)
            ) {
                Lucide(icon = lucide::SEARCH)
                "Search commands…"
                KbdGroup { Kbd {"Ctrl"} Kbd {"J"} }
            }
            text {
                {move || match ran.get() {
                    Some(command) => format!("Last command: {command}"),
                    None => "Press the button or Ctrl+J.".to_owned(),
                }}
            }
            CommandDialog(open = open, title = "Command palette") {
                Palette(open = open, ran = ran)
            }
            ToggleOnCtrlJ(open = open)
        }
    }
}

/// The palette body. CommandDialog takes ChildrenFn, so this is built again on every open.
#[component]
fn Palette(
    open: RwSignal<bool, LocalStorage>,
    ran: RwSignal<Option<&'static str>, LocalStorage>,
) -> impl IntoView {
    let items = move |entries: &'static [Entry]| {
        entries
            .iter()
            .map(|&(value, label, icon, keys)| {
                let run = UnsyncCallback::new(move |()| {
                    ran.set(Some(label));
                    open.set(false);
                });
                view! {
                    CommandItem(value = value, text = label, on_select = run) {
                        Lucide(icon = icon)
                        text {{label}}
                        {(!keys.is_empty()).then(|| view! { CommandShortcut {{keys}} }.into_view())}
                    }
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    };

    view! {
        CommandInput(placeholder = "Type a command or search…", label = "Command")
        CommandList {
            CommandGroup(label = "Navigation") {{items(NAVIGATION)}}
            CommandSeparator()
            CommandGroup(label = "Actions") {{items(ACTIONS)}}
            CommandEmpty {"No commands match."}
        }
    }
}

/// Toggles the palette on Ctrl+J from anywhere in the window, through a capture listener on
/// the window root. The empty box only gives the listener a node to find that root from.
#[component]
fn ToggleOnCtrlJ(open: RwSignal<bool, LocalStorage>) -> impl IntoView {
    let anchor = NodeRef::new();
    let held: Rc<RefCell<Option<ListenerGuard>>> = Rc::default();
    let watching = {
        RenderEffect::new(move |_| {
            // Reading the ref subscribes, so this runs again once the box is mounted.
            if anchor.get().is_none() || held.borrow().is_some() {
                return;
            }
            let Some(root) = anchor.window_root() else {
                return;
            };
            *held.borrow_mut() = root.listen(
                events::KEY_DOWN,
                zgui::vocab::ListenerOptions::CAPTURE,
                move |ev: &mut EventCx<'_, events::KeyDown>| {
                    let j = matches!(&ev.key, Key::Character(c) if c.eq_ignore_ascii_case("j"));
                    if ev.modifiers.primary() && j {
                        ev.prevent_default();
                        open.update(|open| *open = !*open);
                    }
                },
            );
        })
    };
    on_cleanup_local(move || drop(watching));

    view! { box(node_ref = anchor) }
}
