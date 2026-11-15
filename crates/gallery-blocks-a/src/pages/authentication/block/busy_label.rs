use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// A button label that swaps for a spinner and a "working" label while `busy`.
///
/// Both labels sit in one grid cell and only the active one is visible, so the button's content
/// never changes size when the request starts or ends.
#[component]
pub fn BusyLabel(
    busy: RwSignal<bool, LocalStorage>,
    /// What the button says.
    idle: &'static str,
    /// What it says while the request runs.
    working: &'static str,
) -> impl IntoView {
    view! {
        stack(
            class = "auth-busy",
            attr:data-busy = move || busy.get().then(|| "true".to_owned())
        ) {
            text(class = "auth-busy__idle") {{idle}}
            row(class = "auth-busy__working") {
                Spinner(label = working)
                text {{working}}
            }
        }
    }
}
