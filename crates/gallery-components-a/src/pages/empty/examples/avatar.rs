use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("empty.css");

const LUCIA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/lucia.png");
const THEO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/theo.png");
const MEI: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/mei.png");

#[component]
pub fn EmptyAvatar() -> impl IntoView {
    install_stylesheet("example-empty", CSS);

    view! {
        box(class = "doc-grid-2 empty-pair") {
            Empty(class = "empty-outline") {
                EmptyHeader {
                    EmptyMedia {
                        Avatar(size = AvatarSize::Lg, src = LUCIA, label = "Lucía Fernández") {
                            "LF"
                        }
                    }
                    EmptyTitle {"User offline"}
                    EmptyDescription {
                        "Lucía is offline. Leave a message and she'll see it when she's back."
                    }
                }
                EmptyContent {
                    Button(size = ButtonSize::Sm) {"Leave message"}
                }
            }
            Empty(class = "empty-outline") {
                EmptyHeader {
                    EmptyMedia {
                        AvatarGroup {
                            Avatar(src = THEO, label = "Theo Laurent") {"TL"}
                            Avatar(src = MEI, label = "Mei Tanaka") {"MT"}
                            Avatar(label = "Kai Nakamura") {"KN"}
                        }
                    }
                    EmptyTitle {"No team members"}
                    EmptyDescription {"Invite your team to collaborate on this project."}
                }
                EmptyContent {
                    Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                        Lucide(icon = lucide::USER_PLUS)
                        "Invite members"
                    }
                }
            }
        }
    }
}
