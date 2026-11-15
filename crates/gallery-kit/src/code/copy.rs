//! A button that copies text to the clipboard.

use core::time::Duration;
use std::cell::RefCell;
use std::rc::Rc;

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use crate::icons::{LucideProps, lucide};

/// How long the button shows the tick after a copy.
const CONFIRM: Duration = Duration::from_millis(1600);

/// Copies `text` to the standard clipboard. Does nothing outside a running application.
///
/// The clipboard is found through context. [`use_copy`] looks it up once, in a component body,
/// and returns a function to call from listeners.
pub fn copy_text(text: impl Into<zgui::vocab::SharedString>) {
    if let Some(clipboard) = try_use_clipboard() {
        clipboard.set_text(ClipboardKind::Standard, text);
    }
}

/// A function that copies text to the standard clipboard, for listeners. Call it in a component
/// body; the returned closure can be called from anywhere on the UI thread.
pub fn use_copy() -> impl Fn(String) + Clone + 'static {
    let clipboard = try_use_clipboard();
    move |text: String| {
        if let Some(clipboard) = clipboard.as_ref() {
            clipboard.set_text(ClipboardKind::Standard, text);
        }
    }
}

/// An icon button that copies `text`, then shows a tick for a moment.
#[component]
pub fn CopyButton(
    /// What to copy. Read when the button is pressed.
    #[prop(into)]
    text: Signal<String, zgui::reactive::LocalStorage>,
    /// What the button is called for assistive technology.
    #[prop(into, default = "Copy".to_owned())]
    label: String,
    /// The button style.
    #[prop(default = ButtonVariant::Ghost)]
    variant: ButtonVariant,
    /// The button size.
    #[prop(default = ButtonSize::IconSm)]
    size: ButtonSize,
    /// Classes merged after the button's own.
    #[prop(into, optional)]
    class: Classes,
) -> impl IntoView {
    let copied = RwSignal::new_local(false);
    // Looked up once while the button is built.
    let clock = Timers::current();
    let copy = use_copy();
    let timer: Rc<RefCell<Option<zgui::view::time::TimeoutHandle>>> = Rc::new(RefCell::new(None));
    {
        let timer = Rc::clone(&timer);
        on_cleanup_local(move || drop(timer.borrow_mut().take()));
    }
    let press = move |_: &mut EventCx<'_, events::Click>| {
        copy(text.get_untracked());
        copied.set(true);
        if let Some(clock) = clock.as_ref() {
            *timer.borrow_mut() = Some(clock.set_timeout(CONFIRM, move || copied.set(false)));
        }
    };
    let icon = Signal::derive_local(move || {
        if copied.get() {
            lucide::CHECK
        } else {
            lucide::COPY
        }
    });

    view! {
        Button(
            variant = variant,
            size = size,
            class = "gallery-copy",
            class = class,
            a11y:label = label,
            attr:data-copied = move || copied.get().then(|| "true".to_owned()),
            on:click = press
        ) {
            Lucide(icon = icon, size = zgui_ui_icons::IconSize::Sm)
        }
    }
}
