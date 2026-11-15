use zgui::prelude::*;
use zgui::reactive::RenderEffect;

/// Whether `content`, at its natural width, is wider than `room`, the box it has to fit in.
///
/// Content that is crowded changes how it looks (chips drop their names), which changes its
/// width, so the answer is kept for the content as it looks with room: that width is remembered
/// while crowded, and the content gets its room back once that width fits again. When the
/// crowded content changes width by itself (a theme with other type or spacing), the remembered
/// width is out of date, and the content is laid out with room once more to measure it again.
pub fn crowded(room: NodeRef, content: NodeRef) -> Signal<bool, LocalStorage> {
    let space = room.observe_content_size();
    let width = content.observe_content_size();
    let crowded = RwSignal::new_local(false);
    let roomy = StoredValue::new_local(0.0f32);
    let narrow = StoredValue::new_local(None::<f32>);
    let watch = RenderEffect::new(move |_| {
        let (space, width) = (space.get().width.0, width.get().width.0);
        if space <= 0.0 || width <= 0.0 {
            return;
        }
        if !crowded.get_untracked() {
            roomy.set_value(width);
            narrow.set_value(None);
            if width > space {
                crowded.set(true);
            }
            return;
        }
        let restyled = narrow.get_value().is_some_and(|w| (w - width).abs() > 0.5);
        if restyled || roomy.get_value() <= space {
            crowded.set(false);
        } else {
            narrow.set_value(Some(width));
        }
    });
    on_cleanup_local(move || drop(watch));
    Signal::derive_local(move || crowded.get())
}
