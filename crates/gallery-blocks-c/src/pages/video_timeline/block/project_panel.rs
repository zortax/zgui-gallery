use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{FPS, PROJECT, TC_START};
use super::editor::Editor;
use super::kinds::Proxy;
use super::panel_section::PanelSectionProps;
use super::timecode;

/// One read-only line of settings.
fn line(label: &'static str, value: String) -> impl IntoView {
    view! {
        row(class = "vt-prop") {
            text(class = "vt-prop__label") {{label}}
            text(class = "vt-prop__value") {{value}}
        }
    }
}

/// What the inspector shows with no clip selected: the project's settings, in the same pane
/// at the same size as a clip's.
#[component]
pub fn ProjectPanel(editor: Editor) -> impl IntoView {
    let proxy = Binding::controlled(
        Signal::derive_local(move || vec![editor.proxy.get().label().to_owned()]),
        move |value: Vec<String>| {
            let pick = [Proxy::Full, Proxy::Half, Proxy::Quarter]
                .into_iter()
                .find(|p| value.first().is_some_and(|v| v == p.label()));
            if let Some(pick) = pick {
                Editor::put(editor.proxy, pick);
            }
        },
    );
    let caching = Binding::controlled(
        Signal::derive_local(move || {
            vec![if editor.caching.get() { "smart" } else { "off" }.to_owned()]
        }),
        move |value: Vec<String>| match value.first().map(String::as_str) {
            Some("smart") => Editor::put(editor.caching, true),
            Some("off") => Editor::put(editor.caching, false),
            _ => {}
        },
    );
    let cached = move || timecode::span(editor.cached_frames());
    view! {
        column(class = "vt-panel vt-panel--project") {
            row(class = "vt-panel__head") {
                box(class = "vt-panel__icon") {
                    Lucide(icon = lucide::CLAPPERBOARD, size = IconSize::Sm)
                }
                column(class = "vt-panel__titles") {
                    text(class = "vt-panel__name") {{PROJECT}}
                    text(class = "vt-panel__meta") {"Project settings"}
                }
            }
            PanelSection(title = "Timeline") {
                {line("Format", format!("1920 × 1080 · {FPS}p"))}
                {line("Starts", timecode::span(TC_START))}
            }
            PanelSection(title = "Playback") {
                row(class = "vt-prop") {
                    text(class = "vt-prop__label") {"Proxy"}
                    ToggleGroup(value = proxy, size = ToggleSize::Sm, label = "Proxy resolution", class = "vt-choice") {
                        ToggleGroupItem(value = Proxy::Full.label(), label = "Full resolution") {"Full"}
                        ToggleGroupItem(value = Proxy::Half.label(), label = "Half resolution", class = "vt-proxy-half") {"Half"}
                        ToggleGroupItem(value = Proxy::Quarter.label(), label = "Quarter resolution") {"¼"}
                    }
                }
            }
            PanelSection(title = "Render cache") {
                row(class = "vt-prop") {
                    text(class = "vt-prop__label") {"Mode"}
                    ToggleGroup(value = caching, size = ToggleSize::Sm, label = "Render cache", class = "vt-choice") {
                        ToggleGroupItem(value = "smart", label = "Smart cache") {"Smart"}
                        ToggleGroupItem(value = "off", label = "No cache", class = "vt-cache-off") {"Off"}
                    }
                }
                row(class = "vt-prop") {
                    text(class = "vt-prop__label") {"Cached"}
                    text(class = "vt-prop__value vt-panel__cached") {{move || cached()}}
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Xs,
                        class = "vt-panel__clear",
                        disabled = Signal::derive_local(move || editor.cached.with(Vec::is_empty)),
                        on:click = move |_| editor.clear_cache()
                    ) {"Clear"}
                }
            }
        }
    }
}
