use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Attachment;

/// A file or a picture sent with a message.
#[component]
pub fn AttachmentView(attachment: Attachment, mine: bool) -> impl IntoView {
    let side = if mine { "me" } else { "them" };
    match attachment {
        Attachment::File { name, size } => AnyView::new(view! {
            row(class = "chat-file", attr:data-side = side) {
                box(class = "chat-file__icon") {
                    Lucide(icon = lucide::FILE_TEXT)
                }
                column(class = "chat-file__body") {
                    text(class = "chat-file__name") {{name}}
                    text(class = "chat-file__size") {{format!("PDF · {size}")}}
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = format!("Download {name}")
                ) {
                    Lucide(icon = lucide::DOWNLOAD)
                }
            }
        }),
        Attachment::Image { caption, tone } => AnyView::new(view! {
            column(class = "chat-image", attr:data-side = side) {
                box(class = "chat-image__preview", attr:data-tone = tone.to_string()) {
                    Lucide(icon = lucide::IMAGE, size = IconSize::Lg)
                }
                text(class = "chat-image__caption") {{caption}}
            }
        }),
    }
}
