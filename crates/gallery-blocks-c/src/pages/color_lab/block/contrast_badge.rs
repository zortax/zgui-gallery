use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Pass or fail for one WCAG level. Both labels are always in the badge, stacked in one cell,
/// and only the one that applies is visible, so the badge keeps its width when the verdict
/// changes.
#[component]
pub fn ContrastBadge(level: &'static str, pass: Signal<bool, LocalStorage>) -> impl IntoView {
    view! {
        Badge(
            variant = BadgeVariant::Outline,
            class = "lab-verdict",
            attr:data-pass = move || Some(pass.get().to_string()),
            a11y:label = move || format!("{level}: {}", if pass.get() { "pass" } else { "fail" })
        ) {
            stack(class = "lab-verdict__slot") {
                row(class = "lab-verdict__pass") {
                    Lucide(icon = lucide::CHECK, size = IconSize::Sm)
                    text {"Pass"}
                }
                row(class = "lab-verdict__fail") {
                    Lucide(icon = lucide::X, size = IconSize::Sm)
                    text {"Fail"}
                }
            }
        }
    }
}
