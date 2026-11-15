use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn HoverCardRepository() -> impl IntoView {
    install_stylesheet("example-hover-card", include_str!("hover.css"));
    install_stylesheet(
        "example-hover-card-repository",
        include_str!("repository.css"),
    );

    view! {
        row(class = "hover-sentence") {
            text {"The editor is built on"}
            HoverCard {
                HoverCardTrigger(class = "hover-link hover-repo-trigger") {
                    text {"zortax/zgui-editor"}
                }
                HoverCardContent(class = "hover-repo") {
                    row(class = "hover-repo__name") {
                        Lucide(icon = lucide::GIT_BRANCH, size = IconSize::Sm)
                        text {"zortax / zgui-editor"}
                    }
                    text(class = "hover-profile__bio") {
                        "A code editor element for zgui with tree-sitter highlighting, \
                         multiple cursors and a minimap."
                    }
                    row(class = "hover-repo__stats") {
                        row(class = "hover-profile__meta") {
                            box(class = "hover-repo__lang")
                            text {"Rust"}
                        }
                        row(class = "hover-profile__meta") {
                            Lucide(icon = lucide::STAR, size = IconSize::Sm)
                            text {"1.2k"}
                        }
                        row(class = "hover-profile__meta") {
                            Lucide(icon = lucide::GIT_BRANCH, size = IconSize::Sm)
                            text {"87"}
                        }
                    }
                }
            }
            text {"for its highlighting."}
        }
    }
}
