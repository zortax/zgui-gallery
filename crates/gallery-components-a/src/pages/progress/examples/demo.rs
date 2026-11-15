use core::time::Duration;

use zgui::prelude::*;
use zgui::view::time::TimeoutHandle;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("progress.css");

#[component]
pub fn ProgressDemo() -> impl IntoView {
    install_stylesheet("example-progress", CSS);
    let value = RwSignal::new_local(Some(13.0));
    // Half a second after mounting the value jumps to 66; the fill's width transition glides.
    let timer = StoredValue::new_local(None::<TimeoutHandle>);
    let advance = move || value.set(Some(66.0));
    timer.set_value(Some(set_timeout(Duration::from_millis(500), advance)));

    view! {
        Progress(value = value, label = "Upload", class = "progress-wide")
    }
}
