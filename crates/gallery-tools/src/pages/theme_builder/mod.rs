//! The Theme Builder page: tune the active theme live, then export it.
//!
//! The controls write [`Settings`]. An effect turns the settings into declarations and writes them
//! to the window's `ThemeState.overrides`, so the whole gallery follows, not only this page. The
//! border setting is the one thing no token can say; it becomes a small sheet of component rules.

mod controls;
mod export;
mod settings;

use std::cell::RefCell;

use gallery_kit::prelude::*;
use gallery_kit::theme::{ThemeState, use_theme_state};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use controls::{
    BasePickerProps, ControlGroupProps, DepthControlsProps, NeutralControlsProps,
    PrimaryControlsProps, ShapeControlsProps, TypeControlsProps,
};
use export::{ExportPanelProps, USAGE};
use settings::Settings;

use crate::pages::kitchen_sink::display::{BadgesTileProps, ButtonsTileProps, ProgressTileProps};
use crate::pages::kitchen_sink::forms::{ChoicesTileProps, SettingsTileProps, SignInTileProps};
use crate::pages::kitchen_sink::install_sink_sheet;
use crate::pages::kitchen_sink::overlays::OverlaysTileProps;

/// The name the page sheet is installed under.
const SHEET: &str = "gallery-tools-builder";
/// The name the builder's component rules are installed under. It stays installed when the page
/// is left, like the overrides it goes with.
const RULES_SHEET: &str = "gallery-tools-builder-rules";

thread_local! {
    /// The settings the builder last wrote, with the theme they were laid over, so that coming
    /// back to the page shows the controls where they were left.
    static SAVED: RefCell<Option<(&'static str, Settings)>> = const { RefCell::new(None) };
}

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

/// Where the controls start: where they were left, if the overrides they wrote are still in force
/// over the same theme, and otherwise at the active theme itself.
fn starting_point(state: ThemeState) -> Settings {
    let theme = state.theme.get_untracked();
    let kept = !state.overrides.with_untracked(|extra| extra.is_empty());
    SAVED
        .with(|saved| saved.borrow().clone())
        .filter(|(id, _)| kept && *id == theme.id)
        .map_or_else(|| Settings::of(theme), |(_, settings)| settings)
}

#[component]
fn Page() -> impl IntoView {
    install_stylesheet(SHEET, include_str!("builder.css"));
    install_sink_sheet();
    let state = use_theme_state();
    let settings = RwSignal::new_local(starting_point(state));

    // Another theme is another starting point: the controls move to it and the overrides go.
    let rebase = RenderEffect::new(move |previous: Option<&'static str>| {
        let id = state.theme.get().id;
        if previous.is_some_and(|before| before != id) {
            settings.set(Settings::of(state.theme.get_untracked()));
        }
        id
    });
    // The settings, laid over the theme, written where the whole window reads them.
    let apply = RenderEffect::new(move |_: Option<()>| {
        let theme = state.theme.get();
        let current = settings.get();
        let base = Settings::of(theme);
        let overrides = current.overrides(theme, &base);
        if state.overrides.with_untracked(|held| *held != overrides) {
            state.overrides.set(overrides);
        }
        install_stylesheet(RULES_SHEET, &current.rules(&base));
        SAVED.with(|saved| *saved.borrow_mut() = Some((theme.id, current)));
    });
    on_cleanup_local(move || {
        drop(rebase);
        drop(apply);
    });

    let changes =
        Memo::new(move |_| settings.with(|s| s.changes(&Settings::of(state.theme.get()))));
    let summary = move || match changes.get() {
        0 => format!("{}, unchanged.", state.theme.get().name),
        1 => format!("1 change over {}.", state.theme.get().name),
        n => format!("{n} changes over {}.", state.theme.get().name),
    };
    let reset = move |_: &mut EventCx<'_, events::Click>| {
        settings.set(Settings::of(state.theme.get_untracked()));
    };

    view! {
        DocPage(
            title = "Theme Builder",
            lead = "Adjust a theme's colour, radius, density, shadows, motion and fonts, then export the CSS. Changes apply to the whole gallery.",
            trail = vec!["Tools"],
            wide = true
        ) {
            row(class = "builder") {
                column(class = "builder__controls") {
                    ControlGroup(title = "Start from") { BasePicker() }
                    PrimaryControls(settings = settings)
                    NeutralControls(settings = settings)
                    ShapeControls(settings = settings)
                    DepthControls(settings = settings)
                    TypeControls(settings = settings)
                    column(class = "builder__actions") {
                        text(class = "builder__summary") {{summary}}
                        Button(variant = ButtonVariant::Outline, class = "builder__reset", on:click = reset) {"Reset to the theme"}
                    }
                }
                column(class = "builder__preview") {
                    OverlaysTile()
                    box(class = "builder__tiles") {
                        column(class = "builder__col") {
                            SignInTile()
                            BadgesTile()
                            ProgressTile()
                        }
                        column(class = "builder__col") {
                            SettingsTile()
                            ChoicesTile()
                            ButtonsTile()
                        }
                    }
                }
            }
            Section(
                title = "Export",
                description = "The base theme's tokens with your changes applied."
            ) {
                ExportPanel(settings = settings)
            }
            Section(title = "Use it", description = "Load the files into a ThemeProvider.") {
                CodeBlock(code = USAGE, lang = Lang::Rust, title = "src/app.rs")
            }
        }
    }
}
