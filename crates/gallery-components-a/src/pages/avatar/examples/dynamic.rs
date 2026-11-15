use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("dynamic.css");

const PICTURES: [&str; 3] = [
    concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/sam.png"),
    concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/lucia.png"),
    concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/theo.png"),
];

#[component]
pub fn AvatarDynamic() -> impl IntoView {
    install_stylesheet("example-avatar-dynamic", CSS);
    // `src` is a signal: changing it swaps the picture in the mounted avatar.
    let picture = RwSignal::new_local(Some(PICTURES[0].to_owned()));
    let next = RwSignal::new_local(1_usize);
    let change = move |_: &mut EventCx<'_, events::Click>| {
        picture.set(Some(PICTURES[next.get_untracked()].to_owned()));
        next.update(|n| *n = (*n + 1) % PICTURES.len());
    };

    view! {
        row(class = "profile-picture") {
            Avatar(src = picture, label = "Sam Rivera", class = "profile-picture__avatar") {"SR"}
            column(class = "profile-picture__body") {
                text(class = "profile-picture__name") {"Profile picture"}
                text(class = "profile-picture__hint") {"PNG or JPG, at least 256 × 256 pixels."}
                row(class = "doc-row profile-picture__actions") {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        on:click = change
                    ) {
                        Lucide(icon = lucide::UPLOAD)
                        "Change"
                    }
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::Sm,
                        disabled = Signal::derive_local(move || picture.with(Option::is_none)),
                        on:click = move |_| picture.set(None)
                    ) {
                        "Remove"
                    }
                }
            }
        }
    }
}
