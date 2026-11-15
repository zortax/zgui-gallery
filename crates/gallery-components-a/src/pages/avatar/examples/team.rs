use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

const CSS: &str = include_str!("team.css");

const AMARA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/amara.png");
const JONAS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/jonas.png");

#[component]
pub fn AvatarTeam() -> impl IntoView {
    install_stylesheet("example-avatar-team", CSS);

    view! {
        Card(class = "team-card") {
            CardHeader {
                CardTitle {"Team members"}
                CardDescription {"Invite your team members to collaborate."}
            }
            CardContent {
                ItemGroup {
                    Member(name = "Amara Okafor", email = "amara@acme.dev", picture = AMARA,
                        initials = "AO", role = "Owner")
                    Member(name = "Jonas Weber", email = "jonas@acme.dev", picture = JONAS,
                        initials = "JW", role = "Developer")
                    Member(name = "Kai Nakamura", email = "kai@acme.dev", initials = "KN",
                        role = "Billing")
                }
            }
        }
    }
}

/// One row: who they are, and a menu that changes their role.
#[component]
fn Member(
    name: &'static str,
    email: &'static str,
    #[prop(optional)] picture: Option<&'static str>,
    initials: &'static str,
    role: &'static str,
) -> impl IntoView {
    let role = RwSignal::new_local(role.to_owned());

    view! {
        Item(size = ItemSize::Sm, class = "member") {
            ItemMedia {
                Avatar(src = picture.map(str::to_owned), label = name) {{initials}}
            }
            ItemContent {
                ItemTitle {{name}}
                ItemDescription {{email}}
            }
            ItemActions {
                DropdownMenu {
                    DropdownMenuTrigger(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                        text {{move || role.get()}}
                        Lucide(icon = lucide::CHEVRON_DOWN)
                    }
                    DropdownMenuContent(placement = Placement::new(Side::Bottom, Align::End)) {
                        MenuRadioGroup(value = role, label = "Role") {
                            MenuRadioItem(value = "Owner") {"Owner"}
                            MenuRadioItem(value = "Developer") {"Developer"}
                            MenuRadioItem(value = "Billing") {"Billing"}
                            MenuRadioItem(value = "Viewer") {"Viewer"}
                        }
                    }
                }
            }
        }
    }
}
