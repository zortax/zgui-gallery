use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

const CSS: &str = include_str!("split.css");

#[component]
pub fn ButtonGroupSplit() -> impl IntoView {
    install_stylesheet("example-button-group-split", CSS);
    let method = RwSignal::new_local("merge".to_owned());
    let label = move || match method.get().as_str() {
        "squash" => "Squash and merge",
        "rebase" => "Rebase and merge",
        _ => "Merge pull request",
    };

    view! {
        row(class = "doc-row") {
            ButtonGroup(a11y:label = "Merge") {
                Button {
                    Lucide(icon = lucide::GIT_MERGE)
                    text {{label}}
                }
                ButtonGroupSeparator(class = "split-seam")
                DropdownMenu {
                    DropdownMenuTrigger(size = ButtonSize::Icon) {
                        Lucide(icon = lucide::CHEVRON_DOWN, label = "Merge options")
                    }
                    DropdownMenuContent(placement = Placement::new(Side::Bottom, Align::End)) {
                        MenuRadioGroup(value = method, label = "Merge method") {
                            MenuRadioItem(value = "merge") {"Create a merge commit"}
                            MenuRadioItem(value = "squash") {"Squash and merge"}
                            MenuRadioItem(value = "rebase") {"Rebase and merge"}
                        }
                    }
                }
            }
            ButtonGroup(a11y:label = "Repository") {
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                    Lucide(icon = lucide::STAR)
                    "Star"
                }
                ButtonGroupText(class = "split-count") {"2.4k"}
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                    Lucide(icon = lucide::GIT_FORK)
                    "Fork"
                }
                ButtonGroupText(class = "split-count") {"318"}
            }
        }
    }
}
