use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::data::PHOTOS;
use super::developed::DevelopedProps;
use super::look::Look;

/// One photo in the filmstrip, drawn with its own settings, so an edit shows here as it is
/// made. Its flag, rating and label are always laid out; only their state changes.
#[component]
pub fn FilmFrame(room: Darkroom, index: usize) -> impl IntoView {
    let photo = &PHOTOS[index];
    let look = Memo::new(move |_| Look::of(&room.edits.with(|e| e[index]), photo));
    let marks = move || room.marks_of(index);
    let stars = (1..=5u8)
        .map(|n| {
            view! {
                box(
                    class = "pd-film__star",
                    attr:data-on = move || (n <= marks().stars).then(|| "true".to_owned())
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        control(
            class = "pd-film",
            tabindex = Focus::Sequential,
            attr:data-current = move || (room.current.get() == index).then(|| "true".to_owned()),
            attr:data-flag = move || Some(marks().flag.key().to_owned()),
            a11y:role = {Role::ListBoxOption},
            a11y:label = photo.title,
            a11y:selected = move || room.current.get() == index,
            on:click = move |_| room.select(index)
        ) {
            box(class = "pd-film__thumb") {
                Developed(
                    src = Signal::stored_local(photo.thumb),
                    look = Signal::derive_local(move || look.get()),
                    scale = Signal::stored_local(0.08),
                    label = photo.title
                )
                stack(class = "pd-film__flag") {
                    Lucide(icon = lucide::FLAG, size = IconSize::Sm, class = "pd-film__pick")
                    Lucide(icon = lucide::BAN, size = IconSize::Sm, class = "pd-film__reject")
                }
                box(
                    class = "pd-film__edited",
                    attr:data-on = move || room.is_edited(index).then(|| "true".to_owned())
                ) {
                    Lucide(icon = lucide::SLIDERS_HORIZONTAL, size = IconSize::Sm)
                }
            }
            row(class = "pd-film__caption") {
                text(class = "pd-film__number") {{format!("{:02}", index + 1)}}
                row(class = "pd-film__stars") {
                    {stars}
                }
                box(
                    class = "pd-film__label",
                    attr:data-color = move || marks().label.map(|l| l.key().to_owned())
                )
            }
        }
    }
}
