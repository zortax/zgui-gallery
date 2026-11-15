use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::dialogs::Dialogs;
use super::files::{DEVICE, DEVICE_FREE, PLACES, Place};

/// The places sidebar: Recent, the home folders, and the USB drive with its free space. The
/// place shown is filled in; a press on another shows it.
#[component]
pub fn Places(dialogs: Dialogs) -> impl IntoView {
    view! {
        column(class = "sd-places", a11y:role = {Role::List}, a11y:label = "Places") {
            for index in move || (0..PLACES.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                PlaceRow(dialogs = dialogs, place = PLACES[index].0, name = PLACES[index].1, icon = PLACES[index].2)
            }
            box(class = "sd-places__rule")
            text(class = "sd-places__heading") {"Devices"}
            PlaceRow(dialogs = dialogs, place = DEVICE.0, name = DEVICE.1, icon = DEVICE.2, detail = DEVICE_FREE)
        }
    }
}

#[component]
fn PlaceRow(
    dialogs: Dialogs,
    place: Place,
    name: &'static str,
    icon: &'static str,
    #[prop(optional)] detail: Option<&'static str>,
) -> impl IntoView {
    let chooser = dialogs.chooser;
    let here = move || chooser.place.get() == place;

    view! {
        control(
            class = "sd-place",
            tabindex = Focus::Sequential,
            attr:data-here = move || here().then(|| "true".to_owned()),
            a11y:role = {Role::Button},
            a11y:label = name,
            on:click = move |_| chooser.go(place)
        ) {
            Lucide(icon = icon, size = IconSize::Sm)
            column(class = "sd-place__text") {
                text(class = "sd-place__name") {{name}}
                {detail.map(|detail| view! {
                    box(class = "sd-place__meter") {
                        box(class = "sd-place__fill")
                    }
                    text(class = "sd-place__detail") {{detail}}
                }.into_view())}
            }
            {detail.map(|_| view! {
                box(class = "sd-place__eject") { Lucide(icon = lucide::CIRCLE_ARROW_UP, size = IconSize::Sm) }
            }.into_view())}
        }
    }
}
