use zgui::prelude::*;
use zgui::{component, view};

use super::clip::Track;
use super::editor::Editor;
use super::kinds::Landing;
use super::pointer::flag;

/// Where a source dragged from the bin would land: an outline on its track, and one on the
/// track its sound would go to.
#[component]
pub fn DropPreview(editor: Editor) -> impl IntoView {
    let landing = Memo::new(move |_| editor.bin_drag.with(|d| d.and_then(|d| d.landing)));
    let outline = move |sound: bool| {
        let on = move || {
            landing
                .get()
                .and_then(|l: Landing| if sound { l.sound } else { Some(l.track) })
        };
        let place = move || {
            let l = landing.get()?;
            let ppf = editor.ppf.get();
            Some(format!("translateX({}px)", (l.start as f64 * ppf).round()))
        };
        let width = move || {
            let l = landing.get()?;
            Some(format!("{}px", (l.len as f64 * editor.ppf.get()).round()))
        };
        view! {
            box(
                class = "vt-drop",
                attr:data-track = move || on().map(|t: Track| t.code().to_owned()),
                attr:data-shown = move || flag(on().is_some()),
                attr:data-insert = move || flag(landing.get().is_some_and(|l| l.insert)),
                style:transform = place,
                style:width = width,
                a11y:hidden = true
            )
        }
    };
    view! {
        {outline(false)}
        {outline(true)}
    }
}
