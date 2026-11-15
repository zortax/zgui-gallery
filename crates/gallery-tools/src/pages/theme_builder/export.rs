//! The export panel: the theme as it stands, as files to copy.

use gallery_kit::prelude::*;
use gallery_kit::theme::use_theme_state;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::controls::Shared;
use super::settings::{Settings, export};

/// How the exported files are used.
pub(super) const USAGE: &str = r#"use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_tokens::prelude::*;

/// The two files the theme builder exported, next to this source file.
const LIGHT: &str = include_str!("my-theme/light.css");
const DARK: &str = include_str!("my-theme/dark.css");

#[component]
fn App() -> impl IntoView {
    // Each set starts from the stock tokens, so a file only has to name what it changes.
    let light = Theme::light().with_css(LIGHT);
    let dark = Theme::dark().with_css(DARK);
    view! {
        ThemeProvider(light = light, dark = dark, scheme = ColorScheme::System) {
            Card {
                CardHeader { CardTitle {"Themed"} }
                CardContent { Button {"Ship it"} }
            }
        }
    }
}
"#;

/// The exported light set, dark set and component rules, in tabs.
#[component]
pub(super) fn ExportPanel(settings: Shared) -> impl IntoView {
    let state = use_theme_state();
    let light = Memo::new(move |_| {
        let theme = state.theme.get();
        state.overrides.with(|extra| {
            header("light", theme.name) + &export(theme.light_css(), &[&extra.both, &extra.light])
        })
    });
    let dark = Memo::new(move |_| {
        let theme = state.theme.get();
        state.overrides.with(|extra| {
            header("dark", theme.name) + &export(theme.dark_css(), &[&extra.both, &extra.dark])
        })
    });
    let rules = Memo::new(move |_| {
        let theme = state.theme.get();
        // The gallery keeps theme rules out of its previews with a marker no other app needs.
        let own = theme
            .extras
            .replace(":not(.gallery-isolate *)", "")
            .replace(ISOLATE_NOTE, "");
        let own = own.trim();
        let builder = settings.with(|s| s.rules(&Settings::of(theme)));
        let mut text = String::new();
        if !own.is_empty() {
            text.push_str(own);
            text.push_str("\n\n");
        }
        if builder.is_empty() {
            text.push_str(
                "/* The builder adds no component rules: every change above is a token. */\n",
            );
        } else {
            text.push_str("/* From the builder's border setting. */\n");
            text.push_str(&builder);
        }
        text
    });

    view! {
        Tabs(default_value = "light", class = "builder-export") {
            TabsList {
                TabsTrigger(value = "light") {"light.css"}
                TabsTrigger(value = "dark") {"dark.css"}
                TabsTrigger(value = "rules") {"extras.css"}
            }
            TabsContent(value = "light") { LiveCode(code = light, title = "light.css") }
            TabsContent(value = "dark") { LiveCode(code = dark, title = "dark.css") }
            TabsContent(value = "rules") { LiveCode(code = rules, title = "extras.css") }
        }
    }
}

/// The note every gallery extras file carries about the marker, which an export leaves out.
const ISOLATE_NOTE: &str = "/* Every selector ends in :not(.gallery-isolate *), so these rules stay out of the theme\n * previews, which draw other themes inside this one. */\n";

/// The comment a generated file opens with.
fn header(scheme: &str, base: &str) -> String {
    format!(
        "/* A {scheme} token set, built in the zgui gallery from {base}.\n   Load it with Theme::{scheme}().with_css(...). */\n"
    )
}

/// A code block that follows a changing text.
#[component]
fn LiveCode(code: Memo<String>, title: &'static str) -> impl IntoView {
    view! {
        {move || {
            let text = code.get();
            view! { CodeBlock(code = text, lang = Lang::Css, title = title, max_lines = 24) }.into_view()
        }}
    }
}
