use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::input_group::InputGroupButtonSize;
use zgui_ui::prelude::*;

const CSS: &str = include_str!("block_start.css");

#[component]
pub fn InputGroupBlockStart() -> impl IntoView {
    install_stylesheet("example-input-group-block-start", CSS);
    let summary = RwSignal::new_local(String::from("Fix caret jump in read-only fields"));
    let left = move || 72_i64 - summary.with(|text| text.chars().count() as i64);

    view! {
        column(class = "doc-stack") {
            InputGroup {
                InputGroupAddon(align = InputGroupAddonAlign::BlockStart) {
                    InputGroupText(class = "commit__title") {
                        Lucide(icon = lucide::GIT_COMMIT_HORIZONTAL)
                        "Commit summary"
                    }
                    InputGroupText(class = "commit__count") {{move || left().to_string()}}
                }
                InputGroupInput(value = summary, a11y:label = "Commit summary")
            }
            InputGroup {
                InputGroupAddon(align = InputGroupAddonAlign::BlockStart) {
                    InputGroupText(class = "commit__title") {
                        Lucide(icon = lucide::FILE_CODE)
                        "styles.css"
                    }
                    InputGroupButton(
                        size = InputGroupButtonSize::IconXs,
                        class = "commit__action",
                        a11y:label = "Format"
                    ) {
                        Lucide(icon = lucide::SPARKLES)
                    }
                }
                InputGroupTextarea(
                    default_value = ".card {\n    padding: var(--zui-space-xl);\n}",
                    class = "commit__code",
                    a11y:label = "styles.css"
                )
            }
        }
    }
}
