use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::code_samples::CodeSamplesProps;
use super::workspace::Workspace;

/// The request of the tab showing as code to paste somewhere else, with Copy.
#[component]
pub fn CodeDialog(ws: Workspace) -> impl IntoView {
    let open = RwSignal::new_local(false);
    let lang = RwSignal::new_local("curl".to_owned());

    view! {
        Dialog(open = open) {
            DialogTrigger(variant = ButtonVariant::Ghost, size = ButtonSize::Sm, class = "apic-code-open") {
                Lucide(icon = lucide::CODE_XML)
                "Code"
            }
            DialogContent(class = "apic-codegen") {
                CodeSamples(ws = ws, lang = lang)
            }
        }
    }
}
