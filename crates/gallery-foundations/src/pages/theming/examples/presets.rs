use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_tokens::prelude::*;

#[component]
pub fn PresetPlayground() -> impl IntoView {
    install_stylesheet("example-theming-presets", include_str!("presets.css"));
    let preset = RwSignal::new_local(vec![Preset::Ocean.name().to_owned()]);
    let dark = RwSignal::new_local(true);
    let chosen = move || {
        preset
            .with(|names| names.first().and_then(|name| Preset::from_name(name)))
            .unwrap_or_default()
    };

    view! {
        column(class = "presets") {
            row(class = "presets__controls") {
                ToggleGroup(
                    value = preset,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Preset"
                ) {
                    {Preset::ALL
                        .iter()
                        .map(|preset| view! {
                            ToggleGroupItem(value = preset.name()) {{preset.label()}}
                        }.into_view())
                        .collect::<Vec<_>>()}
                }
                row(class = "presets__scheme") {
                    Lucide(icon = lucide::SUN)
                    Switch(checked = dark, a11y:label = "Dark scheme")
                    Lucide(icon = lucide::MOON)
                }
            }
            // A provider inside another declares its tokens on a class of its own and themes
            // only its subtree. Signals in the slots make it switchable without a remount.
            ThemeProvider(
                light = Signal::derive_local(move || chosen().light()),
                dark = Signal::derive_local(move || chosen().dark()),
                scheme = Signal::derive_local(move || {
                    if dark.get() { ColorScheme::Dark } else { ColorScheme::Light }
                })
            ) {
                Sample()
            }
        }
    }
}

/// A few components on the provider's own background, so the whole palette shows.
#[component]
fn Sample() -> impl IntoView {
    // The nearest provider, for values Rust needs: here the primary colour as declared.
    let theme = use_theme();
    let primary = move || {
        theme.as_ref().map(|theme| {
            let scheme = theme.scheme().get();
            let themes = theme.themes();
            let slot = if scheme == ColorScheme::Light {
                themes.light()
            } else {
                themes.dark()
            };
            slot.color().primary().get()
        })
    };

    view! {
        column(class = "presets__surface") {
            Card {
                CardHeader {
                    CardTitle {"Release checklist"}
                    CardDescription {
                        {move || format!("primary: {}", primary().unwrap_or_default())}
                    }
                }
                CardContent(class = "presets__content") {
                    row(class = "presets__line") {
                        Switch(default_checked = true, a11y:label = "Notify the team")
                        text {"Notify the team"}
                        spacer()
                        Badge(variant = BadgeVariant::Secondary) {"3 left"}
                    }
                    Slider(default_value = 64.0, label = "Progress")
                    Input(placeholder = "Add a note", label = "Note")
                }
                CardFooter(class = "presets__actions") {
                    Button(variant = ButtonVariant::Outline) {"Later"}
                    Button {
                        Lucide(icon = lucide::ROCKET)
                        "Ship it"
                    }
                }
            }
        }
    }
}
