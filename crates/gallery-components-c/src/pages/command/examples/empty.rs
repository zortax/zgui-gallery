use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn CommandEmptyState() -> impl IntoView {
    install_stylesheet("example-command", include_str!("command.css"));
    install_stylesheet("example-command-empty", include_str!("empty.css"));

    view! {
        Command(class = "command-card") {
            CommandInput(placeholder = "Search people… (try “zed”)", label = "People")
            CommandList {
                CommandGroup(label = "Team") {
                    CommandItem(value = "olivia", text = "Olivia Martin olivia@acme.dev") {
                        Avatar(size = AvatarSize::Sm, label = "Olivia Martin") {"OM"}
                        "Olivia Martin"
                    }
                    CommandItem(value = "jackson", text = "Jackson Lee jackson@acme.dev") {
                        Avatar(size = AvatarSize::Sm, label = "Jackson Lee") {"JL"}
                        "Jackson Lee"
                    }
                    CommandItem(value = "isabella", text = "Isabella Nguyen isabella@acme.dev") {
                        Avatar(size = AvatarSize::Sm, label = "Isabella Nguyen") {"IN"}
                        "Isabella Nguyen"
                    }
                }
                // Shown only while the filter leaves nothing; announced politely.
                CommandEmpty {
                    column(class = "command-empty") {
                        Lucide(icon = lucide::USERS, size = IconSize::Lg)
                        text(class = "command-empty__title") {"Nobody by that name"}
                        text(class = "command-empty__body") {"Invite them to the workspace."}
                        Button(size = ButtonSize::Sm, variant = ButtonVariant::Outline) {
                            Lucide(icon = lucide::USER_PLUS)
                            "Invite"
                        }
                    }
                }
            }
        }
    }
}
