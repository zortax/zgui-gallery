use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

/// The avatar in the top bar and the account menu it opens.
#[component]
pub fn AccountMenu() -> impl IntoView {
    let team = RwSignal::new_local("acme".to_owned());

    view! {
        DropdownMenu {
            DropdownMenuTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Icon,
                class = "appshell-account",
                a11y:label = "Account"
            ) {
                Avatar(size = AvatarSize::Sm, label = "Sofia Davis") {
                    AvatarFallback {"SD"}
                    AvatarBadge(label = "Online")
                }
            }
            DropdownMenuContent(
                placement = Placement::new(Side::Bottom, Align::End),
                class = "appshell-account__menu"
            ) {
                MenuLabel(class = "appshell-account__who") {
                    text(class = "appshell-account__name") {"Sofia Davis"}
                    text(class = "appshell-account__email") {"sofia@acme.dev"}
                }
                MenuSeparator()
                MenuGroup {
                    MenuItem(shortcut = "Ctrl+Shift+P") {
                        Lucide(icon = lucide::USER, size = IconSize::Sm)
                        text {"Profile"}
                    }
                    MenuItem {
                        Lucide(icon = lucide::CREDIT_CARD, size = IconSize::Sm)
                        text {"Billing"}
                    }
                    MenuItem(shortcut = "Ctrl+,") {
                        Lucide(icon = lucide::SETTINGS, size = IconSize::Sm)
                        text {"Settings"}
                    }
                    MenuItem(shortcut = "?") {
                        Lucide(icon = lucide::KEYBOARD, size = IconSize::Sm)
                        text {"Keyboard shortcuts"}
                    }
                }
                MenuSeparator()
                MenuSub {
                    MenuSubTrigger {
                        Lucide(icon = lucide::USERS, size = IconSize::Sm)
                        text {"Switch team"}
                    }
                    MenuSubContent {
                        MenuRadioGroup(value = team) {
                            MenuRadioItem(value = "acme") {"Acme Inc."}
                            MenuRadioItem(value = "monsters") {"Monsters Ltd."}
                            MenuRadioItem(value = "personal") {"Personal"}
                        }
                        MenuSeparator()
                        MenuItem {
                            Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                            text {"New team"}
                        }
                    }
                }
                MenuItem {
                    Lucide(icon = lucide::LIFE_BUOY, size = IconSize::Sm)
                    text {"Support"}
                }
                MenuSeparator()
                MenuItem(destructive = true, shortcut = "Ctrl+Shift+Q") {
                    Lucide(icon = lucide::LOG_OUT, size = IconSize::Sm)
                    text {"Log out"}
                }
            }
        }
    }
}
