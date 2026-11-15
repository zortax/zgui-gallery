use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::console::Console;
use super::line::grouped;

/// "128 new lines ↓": floats over the bottom of the list while the view is scrolled back, and
/// pressing it goes back to the newest line and follows it again.
///
/// It is an overlay, positioned over the list rather than placed in it, and it is always
/// there: hidden it is transparent and lets presses through, so showing it moves nothing.
#[component]
pub fn TailPill(console: Console) -> impl IntoView {
    let shown = move || !console.following.get();
    let label = move || match console.unseen.get() {
        0 => "Back to newest".to_owned(),
        1 => "1 new line".to_owned(),
        n => format!("{} new lines", grouped(n)),
    };

    view! {
        control(
            class = "logcon-pill",
            tabindex = move || if shown() { Focus::Sequential } else { Focus::Programmatic },
            attr:data-on = move || shown().then(|| "true".to_owned()),
            a11y:label = move || format!("{}, follow the newest line", label()),
            a11y:hidden = move || !shown(),
            on:click = move |_| console.resume()
        ) {
            text(class = "logcon-pill__text") {{move || label()}}
            Lucide(icon = lucide::ARROW_DOWN)
        }
    }
}
