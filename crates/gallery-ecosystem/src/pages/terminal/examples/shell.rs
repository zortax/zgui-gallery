use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_terminal::portable_pty::CommandBuilder;
use zgui_terminal::transport::Pty;
use zgui_terminal::{ExitStatus, TerminalConfig, TerminalHandle, TerminalProps, TransportError};
use zgui_ui::prelude::*;

/// Runs the user's shell behind a pseudo terminal, in the home directory.
fn spawn_shell() -> Result<Pty, TransportError> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_owned());
    let mut command = CommandBuilder::new(shell);
    // What programs look up to learn what this terminal can draw.
    command.env("TERM", "xterm-256color");
    command.env("COLORTERM", "truecolor");
    if let Some(home) = std::env::var_os("HOME") {
        command.cwd(home);
    }
    Pty::spawn(command)
}

/// A shell that starts when it is mounted and stops when it is unmounted.
///
/// Bumping `generation` from outside remounts it, which is a restart.
#[component]
pub fn ShellSession(
    font_size: RwSignal<f64, LocalStorage>,
    padding: RwSignal<f64, LocalStorage>,
    generation: RwSignal<u32, LocalStorage>,
) -> impl IntoView {
    let handle = RwSignal::new_local(None::<TerminalHandle>);
    let exited = RwSignal::new_local(None::<ExitStatus>);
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

    // Fonts and spacing are configuration, not CSS: the terminal measures its cell from them.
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

    let transport = match spawn_shell() {
        Ok(pty) => pty,
        Err(error) => {
            return AnyView::new(view! {
                column(class = "term-message") {
                    Lucide(icon = lucide::TERMINAL)
                    text(class = "term-message__title") {"No shell could be started"}
                    text {{error.to_string()}}
                }
            });
        }
    };

    AnyView::new(view! {
        box(class = "term-frame") {
            Terminal(
                class = "term",
                transport = transport,
                config = config,
                on_ready = Box::new(move |terminal| handle.set(Some(terminal))) as Box<dyn Fn(_)>,
                on_exit = Box::new(move |status| exited.set(Some(status))) as Box<dyn Fn(_)>
            )
            if move || exited.get().is_some() {
                column(class = "term-message term-message--over") {
                    text(class = "term-message__title") {{move || match exited.get() {
                        Some(ExitStatus { code: Some(code), .. }) => {
                            format!("The shell exited with status {code}")
                        }
                        _ => "The shell exited".to_owned(),
                    }}}
                    Button(
                        size = ButtonSize::Sm,
                        on:click = move |_| generation.update(|g| *g += 1)
                    ) {
                        Lucide(icon = lucide::ROTATE_CCW)
                        "Start again"
                    }
                }
            } else {}
        }
    })
}
