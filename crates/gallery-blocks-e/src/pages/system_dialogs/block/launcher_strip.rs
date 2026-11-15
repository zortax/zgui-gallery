use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::dialogs::Dialogs;
use super::kind::Kind;

/// The strip under the editor: one button per dialog, and the switch that sends the next one
/// to a window of its own instead of the page.
///
/// A button whose dialog is up in a window keeps its place and only fills in, so the strip
/// never moves.
#[component]
pub fn LauncherStrip(dialogs: Dialogs) -> impl IntoView {
    let label = NodeRef::new();
    let can_open_windows = dialogs.windows.with_value(Option::is_some);

    view! {
        row(class = "sd-dock") {
            row(class = "sd-strip", a11y:role = {Role::Toolbar}, a11y:label = "Dialogs") {
                for kind in move || Kind::ALL.to_vec(), key = |kind: &Kind| *kind {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::Sm,
                        class = "sd-strip__button",
                        attr:data-kind = kind.slug(),
                        attr:data-up = move || (dialogs.open.get() == Some(kind)).then(|| "true".to_owned()),
                        on:click = move |_| dialogs.show(kind)
                    ) {
                        Lucide(icon = kind.icon())
                        text {{kind.label()}}
                    }
                }
                box(class = "sd-strip__rule")
                row(class = "sd-strip__window") {
                    Lucide(icon = lucide::APP_WINDOW)
                    label(class = "sd-strip__label", node_ref = label) {"Open as window"}
                    Switch(
                        checked = dialogs.as_window,
                        disabled = Signal::stored_local(!can_open_windows),
                        labelled_by = label,
                        class = "sd-strip__switch"
                    )
                }
            }
        }
    }
}
