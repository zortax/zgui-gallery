use gallery_kit::icons::IconSize;
use zgui::prelude::*;
use zgui::{component, view};

use super::dialogs::Dialogs;
use super::file_icon::FileIconProps;
use super::files::{Art, ENTRIES, FileKind};

/// The selection's thumbnail, in a frame of fixed size that is there before anything is
/// selected: a photo for an image, a page for a document, a large icon for anything else.
#[component]
pub fn Thumbnail(dialogs: Dialogs) -> impl IntoView {
    let chooser = dialogs.chooser;
    let picture = move || {
        let Some(entry) = chooser.selected.get() else {
            return AnyView::new(view! { box(class = "sd-thumb__none") });
        };
        let file = ENTRIES[entry];
        match (file.kind, file.art) {
            (FileKind::Image, Some(art)) => AnyView::new(view! { Photo(art = art) }),
            (kind, _) if kind.is_document() => {
                AnyView::new(view! { Page(kind = kind, name = file.name) })
            }
            (kind, _) => AnyView::new(view! { FileIcon(kind = kind, size = IconSize::Lg) }),
        }
    };

    view! {
        box(class = "sd-thumb", a11y:hidden = true) {{picture}}
    }
}

/// A photo, drawn from its colours: the sky, a low sun, and a ridge across the foreground.
#[component]
fn Photo(art: Art) -> impl IntoView {
    let landscape = art.width >= art.height;
    let sky = format!(
        "linear-gradient(180deg, {} 0%, {} 100%)",
        art.sky, art.ground
    );

    view! {
        box(class = "sd-photo", attr:data-landscape = landscape.to_string(), style:background-image = sky) {
            box(class = "sd-photo__sun", style:background-color = art.sun)
            box(class = "sd-photo__ridge", style:background-color = art.ground)
            box(class = "sd-photo__ridge sd-photo__ridge--near", style:background-color = art.ground)
        }
    }
}

/// A document's first page: a title line, text, and a badge with the file's extension.
#[component]
fn Page(kind: FileKind, name: &'static str) -> impl IntoView {
    let badge = name
        .rsplit_once('.')
        .map_or("", |(_, ext)| ext)
        .to_uppercase();
    let lines: Vec<_> = (0..9)
        .map(|i| {
            let short = matches!(i, 3 | 8).then(|| "true".to_owned());
            view! { box(class = "sd-page__line", attr:data-short = short) }.into_view()
        })
        .collect();

    view! {
        column(class = "sd-page", attr:data-tint = kind.tint()) {
            box(class = "sd-page__title") {}
            {lines}
            text(class = "sd-page__badge") {{badge}}
        }
    }
}
