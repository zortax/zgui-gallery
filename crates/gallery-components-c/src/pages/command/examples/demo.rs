use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn CommandDemo() -> impl IntoView {
    install_stylesheet("example-command", include_str!("command.css"));

    view! {
        Command(class = "command-card") {
            CommandInput(placeholder = "Type a command or search…", label = "Command")
            CommandList {
                CommandGroup(label = "Suggestions") {
                    CommandItem(value = "calendar", text = "Calendar") {
                        Lucide(icon = lucide::CALENDAR)
                        "Calendar"
                    }
                    CommandItem(value = "emoji", text = "Search Emoji") {
                        Lucide(icon = lucide::SMILE)
                        "Search Emoji"
                    }
                    CommandItem(value = "calculator", text = "Calculator", disabled = true) {
                        Lucide(icon = lucide::CALCULATOR)
                        "Calculator"
                    }
                }
                CommandSeparator()
                CommandGroup(label = "Settings") {
                    CommandItem(value = "profile", text = "Profile") {
                        Lucide(icon = lucide::USER)
                        "Profile"
                        CommandShortcut {"⌘P"}
                    }
                    CommandItem(value = "billing", text = "Billing") {
                        Lucide(icon = lucide::CREDIT_CARD)
                        "Billing"
                        CommandShortcut {"⌘B"}
                    }
                    CommandItem(value = "settings", text = "Settings") {
                        Lucide(icon = lucide::SETTINGS)
                        "Settings"
                        CommandShortcut {"⌘S"}
                    }
                }
                CommandEmpty {"No results found."}
            }
        }
    }
}
