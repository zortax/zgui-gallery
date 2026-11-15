use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn CheckboxUncontrolled() -> impl IntoView {
    install_stylesheet("example-checkbox-state", CSS);
    let last = RwSignal::new_local(None::<Checked>);

    view! {
        column(class = "doc-stack") {
            row(class = "checkbox-state") {
                // The box owns its state from default_checked; on_change observes each press.
                Checkbox(
                    default_checked = Checked::Yes,
                    a11y:label = "Show line numbers",
                    on_change = UnsyncCallback::new(move |next: Checked| last.set(Some(next)))
                )
                text {"Show line numbers"}
            }
            row(class = "checkbox-state") {
                text {"on_change"}
                text(class = "checkbox-state__value") {
                    {move || last.get().map_or("—".to_owned(), |c| format!("Checked::{c:?}"))}
                }
            }
        }
    }
}
