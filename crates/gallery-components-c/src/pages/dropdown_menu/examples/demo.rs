use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn DropdownMenuDemo() -> impl IntoView {
    let toasts = use_toaster();
    let chose = move |what: &'static str| {
        UnsyncCallback::new(move |()| {
            if let Some(toasts) = toasts {
                toasts.push(Toast::new(what).duration(core::time::Duration::from_secs(2)));
            }
        })
    };

    view! {
        DropdownMenu {
            DropdownMenuTrigger(variant = ButtonVariant::Outline, class = "dropdown-demo-trigger") {
                "Open"
            }
            DropdownMenuContent(class = "dropdown-demo") {
                MenuLabel {"My Account"}
                MenuGroup {
                    MenuItem(shortcut = "⇧⌘P", on_select = chose("Profile")) {
                        Lucide(icon = lucide::USER)
                        "Profile"
                    }
                    MenuItem(shortcut = "⌘B", on_select = chose("Billing")) {
                        Lucide(icon = lucide::CREDIT_CARD)
                        "Billing"
                    }
                    MenuItem(shortcut = "⌘S", on_select = chose("Settings")) {
                        Lucide(icon = lucide::SETTINGS)
                        "Settings"
                    }
                    MenuItem(shortcut = "⌘K", on_select = chose("Keyboard shortcuts")) {
                        Lucide(icon = lucide::KEYBOARD)
                        "Keyboard shortcuts"
                    }
                }
                MenuSeparator()
                MenuGroup {
                    MenuItem(on_select = chose("Team")) {
                        Lucide(icon = lucide::USERS)
                        "Team"
                    }
                    MenuSub {
                        MenuSubTrigger(class = "dropdown-demo-invite") {
                            Lucide(icon = lucide::USER_PLUS)
                            "Invite users"
                        }
                        MenuSubContent {
                            MenuItem(on_select = chose("Invite by email")) {
                                Lucide(icon = lucide::MAIL)
                                "Email"
                            }
                            MenuItem(on_select = chose("Invite by message")) {
                                Lucide(icon = lucide::MESSAGE_SQUARE)
                                "Message"
                            }
                            MenuSeparator()
                            MenuItem(on_select = chose("More invite options")) {
                                Lucide(icon = lucide::CIRCLE_PLUS)
                                "More…"
                            }
                        }
                    }
                    MenuItem(shortcut = "⌘+T", on_select = chose("New team")) {
                        Lucide(icon = lucide::PLUS)
                        "New Team"
                    }
                }
                MenuSeparator()
                MenuItem(on_select = chose("GitHub")) {
                    Lucide(icon = lucide::GITHUB)
                    "GitHub"
                }
                MenuItem(on_select = chose("Support")) {
                    Lucide(icon = lucide::LIFE_BUOY)
                    "Support"
                }
                MenuItem(disabled = true) {
                    Lucide(icon = lucide::CLOUD)
                    "API"
                }
                MenuSeparator()
                MenuItem(shortcut = "⇧⌘Q", on_select = chose("Signed out")) {
                    Lucide(icon = lucide::LOG_OUT)
                    "Log out"
                }
            }
        }
    }
}
