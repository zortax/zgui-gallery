use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Label, shortcut, icon.
const TOOLS: &[(&str, &str, &str)] = &[
    ("Bold", "Ctrl+B", lucide::BOLD),
    ("Italic", "Ctrl+I", lucide::ITALIC),
    ("Underline", "Ctrl+U", lucide::UNDERLINE),
    ("Strikethrough", "Ctrl+Shift+X", lucide::STRIKETHROUGH),
    ("Link", "Ctrl+K", lucide::LINK),
];

#[component]
pub fn TooltipDemo() -> impl IntoView {
    install_stylesheet("example-tooltip-demo", include_str!("demo.css"));
    let buttons = TOOLS
        .iter()
        .map(|(label, keys, icon)| {
            view! { ToolButton(label = label, keys = keys, icon = icon) }.into_view()
        })
        .collect::<Vec<_>>();

    view! {
        row(class = "tooltip-toolbar", a11y:role = {Role::Toolbar}, a11y:label = "Formatting") {
            {buttons}
        }
    }
}

#[component]
fn ToolButton(label: &'static str, keys: &'static str, icon: &'static str) -> impl IntoView {
    view! {
        Tooltip {
            TooltipTrigger(class = format!("tooltip-tool-{}", label.to_lowercase())) {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Icon,
                    a11y:label = label
                ) {
                    Lucide(icon = icon)
                }
            }
            TooltipContent {
                row(class = "tooltip-toolbar__tip") {
                    text {{label}}
                    Shortcut(keys = keys)
                }
            }
        }
    }
}

/// One key cap per `+`-separated key. Built inside the content, which is rebuilt on every show.
#[component]
fn Shortcut(keys: &'static str) -> impl IntoView {
    let caps = keys
        .split('+')
        .map(|key| view! { Kbd {{key}} }.into_view())
        .collect::<Vec<_>>();
    view! { KbdGroup {{caps}} }
}
