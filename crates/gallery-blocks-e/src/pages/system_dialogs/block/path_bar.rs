use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::dialogs::Dialogs;
use super::files::{HOME, Place, USB};
use super::fs::{crumbs, name_of};

/// The path bar and the location field, in one stacked slot.
///
/// Both are always mounted and share one grid cell, which is as tall as the taller of the
/// two, so Ctrl+L swaps them without the list below moving by a pixel. The one away is
/// `visibility: hidden`, which also takes it out of the tab order and out of reach of the
/// pointer.
#[component]
pub fn PathBar(dialogs: Dialogs) -> impl IntoView {
    let chooser = dialogs.chooser;
    let shown = move |editing: bool| move || Some((chooser.editing.get() == editing).to_string());
    let location = Binding::controlled(
        Signal::derive_local(move || chooser.location.get()),
        move |text: String| chooser.type_location(text),
    );
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if matches!(ev.key, Key::Named(NamedKey::Enter)) {
            dialogs.submit_location();
            ev.prevent_default();
            ev.stop_propagation();
        }
    };

    view! {
        box(class = "sd-path sd-stack") {
            row(class = "sd-path__crumbs", attr:data-shown = shown(false), a11y:role = {Role::Navigation}, a11y:label = "Path") {
                for crumb in move || crumbs(chooser.place.get()), key = |p: &Place| *p {
                    Crumb(dialogs = dialogs, crumb = crumb)
                }
            }
            box(class = "sd-path__field", attr:data-shown = shown(true), on:key_down = on_key) {
                Input(
                    value = location,
                    invalid = Signal::derive_local(move || chooser.location_error.get()),
                    node_ref = chooser.location_field,
                    label = "Location",
                    placeholder = "Type a path, such as ~/Pictures",
                    class = "sd-path__input"
                )
            }
        }
    }
}

/// One folder of the path. The first carries the icon of its tree; the current one is the
/// last, and reads as plain text in the foreground colour.
#[component]
fn Crumb(dialogs: Dialogs, crumb: Place) -> impl IntoView {
    let chooser = dialogs.chooser;
    let icon = match crumb {
        Place::Recent => Some(lucide::CLOCK),
        Place::Folder(HOME) => Some(lucide::HOUSE),
        Place::Folder(USB) => Some(lucide::USB),
        Place::Folder(_) => None,
    };
    let current = move || chooser.place.get() == crumb;
    let is_root = icon.is_some();

    view! {
        row(class = "sd-crumb") {
            if move || !is_root {
                box(class = "sd-crumb__sep") { Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm) }
            } else {}
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "sd-crumb__button",
                attr:data-current = move || current().then(|| "true".to_owned()),
                on:click = move |_| chooser.go(crumb)
            ) {
                {icon.map(|icon| view! { Lucide(icon = icon) }.into_view())}
                text {{name_of(crumb)}}
            }
        }
    }
}
