use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::geom::{CssPx, Point};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ContextMenuDemo() -> impl IntoView {
    install_stylesheet("example-context-menu", include_str!("context_menu.css"));
    let starred = RwSignal::new_local(false);
    let toasts = use_toaster();
    let say = move |what: &'static str| {
        UnsyncCallback::new(move |()| {
            if let Some(toasts) = toasts {
                toasts.push(Toast::new(what).duration(core::time::Duration::from_secs(2)));
            }
        })
    };

    view! {
        ContextMenu {
            ContextMenuTrigger(class = "context-file") {
                FileCard(starred = starred)
            }
            ContextMenuContent(class = "context-demo-menu") {
                MenuItem(on_select = say("Opened quarterly-report.pdf")) {
                    Lucide(icon = lucide::FOLDER_OPEN)
                    "Open"
                }
                MenuSub {
                    MenuSubTrigger(inset = true) {"Open with"}
                    MenuSubContent {
                        MenuItem(on_select = say("Opened in Preview")) {"Preview"}
                        MenuItem(on_select = say("Opened in Firefox")) {"Firefox"}
                        MenuSeparator()
                        MenuItem {"Choose application…"}
                    }
                }
                MenuSeparator()
                MenuItem(shortcut = "F2", inset = true) {"Rename"}
                MenuItem(shortcut = "Ctrl+D", on_select = say("Duplicated")) {
                    Lucide(icon = lucide::COPY)
                    "Duplicate"
                }
                MenuSub {
                    MenuSubTrigger {
                        Lucide(icon = lucide::SHARE_2)
                        "Share"
                    }
                    MenuSubContent {
                        MenuItem(on_select = say("Link copied")) {
                            Lucide(icon = lucide::LINK)
                            "Copy link"
                        }
                        MenuItem(on_select = say("Email drafted")) {
                            Lucide(icon = lucide::MAIL)
                            "Email"
                        }
                    }
                }
                MenuSeparator()
                MenuCheckboxItem(checked = starred) {"Starred"}
                MenuSeparator()
                MenuItem(destructive = true, shortcut = "Del", on_select = say("Moved to trash")) {
                    Lucide(icon = lucide::TRASH_2)
                    "Move to trash"
                }
            }
        }
    }
}

/// The region's content. It is built inside the trigger, so it can reach the trigger's
/// `ContextMenuPlace` and open the same menu from a button or the keyboard.
#[component]
fn FileCard(starred: RwSignal<bool, LocalStorage>) -> impl IntoView {
    let place = ContextMenuPlace::current();
    let more = NodeRef::new();
    let open_below = {
        move || {
            let (Some(place), Some(bounds)) = (place, more.window_bounds()) else {
                return;
            };
            let scale = more.scale();
            let left = bounds.origin.x.0 / scale;
            let bottom = (bounds.origin.y.0 + bounds.size.height.0) / scale;
            place.open_at(Point::new(CssPx(left), CssPx(bottom + 4.0)));
        }
    };
    let on_key = {
        move |ev: &mut EventCx<'_, events::KeyDown>| {
            let shift_f10 = ev.modifiers.shift() && ev.key == Key::Named(NamedKey::F10);
            if shift_f10 || ev.key == Key::Named(NamedKey::ContextMenu) {
                ev.prevent_default();
                open_below();
            }
        }
    };

    view! {
        row(class = "context-file__card", tabindex = Focus::Sequential, on:key_down = on_key) {
            box(class = "context-file__icon") {
                Lucide(icon = lucide::FILE_TEXT, size = IconSize::Lg)
            }
            column(class = "context-file__body") {
                text(class = "context-file__name") {"quarterly-report.pdf"}
                text(class = "context-file__meta") {
                    {move || if starred.get() { "Starred · 2.4 MB" } else { "2.4 MB · Edited" }}
                }
            }
            Button(
                node_ref = more,
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                class = "context-file-more",
                a11y:label = "More actions",
                on:click = move |_| open_below()
            ) {
                Lucide(icon = lucide::ELLIPSIS_VERTICAL)
            }
        }
    }
}
