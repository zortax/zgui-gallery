use core::time::Duration;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::view::time::IntervalHandle;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("upload.css");

const SIZE_MB: f64 = 48.6;

#[component]
pub fn ProgressUpload() -> impl IntoView {
    install_stylesheet("example-progress-upload", CSS);
    // Megabytes sent so far; `None` before the upload starts.
    let sent = RwSignal::new_local(None::<f64>);
    let ticker = StoredValue::new_local(None::<IntervalHandle>);
    // The window's clock, taken once while the component is built.
    let clock = StoredValue::new_local(Timers::current().expect("a body runs in a window"));
    let stop = move || ticker.set_value(None);
    let start = move |_: &mut EventCx<'_, events::Click>| {
        sent.set(Some(0.0));
        // Stands in for a real transfer reporting how much it has written.
        let tick = move || {
            let next = (sent.get_untracked().unwrap_or(0.0) + 1.7).min(SIZE_MB);
            sent.set(Some(next));
            if next >= SIZE_MB {
                stop();
            }
        };
        let every = Duration::from_millis(120);
        let handle = clock.with_value(|clock| clock.set_interval(every, tick));
        ticker.set_value(Some(handle));
    };
    let cancel = move |_: &mut EventCx<'_, events::Click>| {
        stop();
        sent.set(None);
    };
    // Before the upload starts the bar is empty rather than indeterminate.
    let progress = Signal::derive_local(move || Some(sent.get().unwrap_or(0.0)));
    let uploading = move || sent.get().is_some_and(|mb| mb < SIZE_MB);
    let finished = move || sent.get().is_some_and(|mb| mb >= SIZE_MB);
    let status = move || match sent.get() {
        None => format!("{SIZE_MB} MB · ready to upload"),
        Some(mb) if mb >= SIZE_MB => "Uploaded".to_owned(),
        Some(mb) => format!("{mb:.1} of {SIZE_MB} MB · {:.0}%", mb / SIZE_MB * 100.0),
    };

    view! {
        Item(variant = ItemVariant::Outline, class = "upload") {
            ItemMedia(variant = ItemMediaVariant::Icon) {
                Lucide(icon = lucide::FILE_VIDEO_CAMERA)
            }
            ItemContent {
                ItemTitle {"product-tour.mp4"}
                ItemDescription {{status}}
            }
            ItemActions {
                if move || uploading() {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::Sm,
                        on:click = cancel
                    ) {
                        "Cancel"
                    }
                } else {}
                if move || finished() {
                    Lucide(icon = lucide::CIRCLE_CHECK, label = "Uploaded", class = "upload__done")
                } else {}
                if move || sent.with(Option::is_none) {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        on:click = start
                    ) {
                        Lucide(icon = lucide::UPLOAD)
                        "Upload"
                    }
                } else {}
            }
            ItemFooter {
                Progress(value = progress, max = SIZE_MB, label = "Uploading product-tour.mp4")
            }
        }
    }
}
