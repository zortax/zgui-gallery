use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::demo::DemoSessionProps;
use super::shell::ShellSessionProps;

const CSS: &str = include_str!("terminal.css");

#[component]
pub fn TerminalPlayground() -> impl IntoView {
    install_stylesheet("example-terminal", CSS);
    let tab = RwSignal::new_local("shell".to_owned());
    let font_size = RwSignal::new_local(13.0);
    let padding = RwSignal::new_local(10.0);
    // A new generation remounts the session: the old program stops, a new one starts.
    let generation = RwSignal::new_local(0u32);

    view! {
        Tabs(value = tab, label = "Terminal", class = "term-playground") {
            row(class = "term-toolbar") {
                TabsList {
                    TabsTrigger(value = "shell") {
                        Lucide(icon = lucide::SQUARE_TERMINAL)
                        "Shell"
                    }
                    TabsTrigger(value = "demo", class = "term-tab-demo") {
                        Lucide(icon = lucide::SPARKLES)
                        "Demo"
                    }
                }
                spacer()
                row(class = "term-toolbar__control") {
                    text {{move || format!("Font {}px", font_size.get())}}
                    Slider(
                        value = font_size,
                        min = 9.0,
                        max = 22.0,
                        step = 1.0,
                        label = "Font size",
                        class = "term-toolbar__slider"
                    )
                }
                row(class = "term-toolbar__control") {
                    text {{move || format!("Padding {}px", padding.get())}}
                    Slider(
                        value = padding,
                        min = 0.0,
                        max = 32.0,
                        step = 2.0,
                        label = "Padding",
                        class = "term-toolbar__slider"
                    )
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| generation.update(|g| *g += 1)
                ) {
                    Lucide(icon = lucide::ROTATE_CCW)
                    "Restart"
                }
            }
            // Content mounts only while its tab is selected, so the shell runs only then.
            TabsContent(value = "shell", class = "term-content") {
                // Rebuilt for each generation: the old session is dropped, a new one starts.
                {{move || {
                    generation.get();
                    view! {
                        ShellSession(font_size = font_size, padding = padding, generation = generation)
                    }
                }}}
            }
            TabsContent(value = "demo", class = "term-content") {
                {{move || {
                    generation.get();
                    view! { DemoSession(font_size = font_size, padding = padding) }
                }}}
            }
        }
    }
}
