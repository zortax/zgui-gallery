use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::lab::Lab;

/// A line that is always there and fades in when the chroma asked for does not fit in sRGB,
/// so the message never pushes the rows below it down.
#[component]
pub fn GamutHint(lab: Lab) -> impl IntoView {
    let message = move || {
        lab.clipped()
            .map(|(asked, kept)| format!("Outside sRGB: chroma {asked:.3} is shown as {kept:.3}"))
    };
    // The text stays while the line fades out, rather than vanishing before it.
    let last = StoredValue::new_local(String::new());
    let text = move || {
        if let Some(message) = message() {
            last.set_value(message);
        }
        last.get_value()
    };

    view! {
        row(
            class = "lab-hint",
            attr:data-shown = move || message().map(|_| "true".to_owned()),
            a11y:role = {Role::Status},
            a11y:live = zgui::vocab::Live::Polite
        ) {
            Lucide(icon = lucide::TRIANGLE_ALERT, size = IconSize::Sm)
            text(class = "lab-hint__text") {{move || text()}}
        }
    }
}
