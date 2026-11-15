use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_terminal::{TerminalConfig, TerminalHandle, TerminalProps};

use super::peer::{self, Script};

/// A terminal in front of the scripted program of `peer.rs`.
#[component]
pub fn DemoSession(
    font_size: RwSignal<f64, LocalStorage>,
    padding: RwSignal<f64, LocalStorage>,
) -> impl IntoView {
    let handle = RwSignal::new_local(None::<TerminalHandle>);
    let fonts = crate::mono::theme_mono_signal(); // gallery:hide
    let config = TerminalConfig {
        font_family: vec!["JetBrains Mono".to_owned(), "monospace".to_owned()],
        font_size: font_size.get_untracked() as f32,
        padding: padding.get_untracked() as f32,
        ..TerminalConfig::default()
    };
    // gallery:hide-start
    let config = TerminalConfig {
        font_family: fonts.get_untracked(),
        ..config
    };
    // gallery:hide-end

    let sizing = RenderEffect::new(move |_| {
        let (size, pad) = (font_size.get() as f32, padding.get() as f32);
        let family = fonts.get(); // gallery:hide
        if let Some(terminal) = handle.get() {
            terminal.update_config(|config| {
                config.font_size = size;
                config.padding = pad;
                config.font_family = family; // gallery:hide
            });
        }
    });
    on_cleanup_local(move || drop(sizing));

    view! {
        box(class = "term-frame") {
            Terminal(
                class = "term",
                transport = peer::start(Script::Showcase),
                config = config,
                on_ready = Box::new(move |terminal| handle.set(Some(terminal))) as Box<dyn Fn(_)>
            )
        }
    }
}
