use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("toolbar.css");

#[component]
pub fn ToggleToolbar() -> impl IntoView {
    install_stylesheet("example-toggle-toolbar", CSS);
    let preview = RwSignal::new_local(true);
    let wrap = RwSignal::new_local(false);
    let minimap = RwSignal::new_local(true);

    view! {
        column(class = "md-editor") {
            row(class = "md-editor__bar", a11y:role = {Role::Toolbar}, a11y:label = "View") {
                text(class = "md-editor__file") {"README.md"}
                spacer()
                Tooltip {
                    TooltipTrigger {
                        Toggle(pressed = wrap, size = ToggleSize::Sm, label = "Word wrap") {
                            Lucide(icon = lucide::TEXT_WRAP)
                        }
                    }
                    TooltipContent {"Word wrap"}
                }
                Tooltip {
                    TooltipTrigger {
                        Toggle(pressed = minimap, size = ToggleSize::Sm, label = "Minimap") {
                            Lucide(icon = lucide::MAP)
                        }
                    }
                    TooltipContent {"Minimap"}
                }
                Toggle(pressed = preview, variant = ToggleVariant::Outline, size = ToggleSize::Sm) {
                    Lucide(icon = lucide::EYE)
                    "Preview"
                }
            }
            row(class = "md-editor__body") {
                column(
                    class = "md-editor__source",
                    attr:data-wrap = move || wrap.get().then(|| "true".to_owned())
                ) {
                    text {"# Launch checklist"}
                    text {"- [x] Freeze the release branch on Thursday afternoon"}
                    text {"- [ ] Publish the migration guide"}
                }
                if move || minimap.get() {
                    box(class = "md-editor__minimap")
                } else {}
                if move || preview.get() {
                    column(class = "md-editor__preview") {
                        text(class = "md-editor__h1") {"Launch checklist"}
                        text {"☑ Freeze the release branch on Thursday afternoon"}
                        text {"☐ Publish the migration guide"}
                    }
                } else {}
            }
        }
    }
}
